/**
 * @file Vite plugins that build the wasm package with wasm-pack, and rebuild it
 * when Rust sources change.
 */
import { spawn } from 'node:child_process'
import path from 'node:path'

// Paths holding the Rust sources that end up in the wasm package, relative
// to www/. Vite doesn't watch the ones outside www/ by default.
const rustPaths = ['../Cargo.toml', '../Cargo.lock', '../crates', 'Cargo.toml', 'src']

/**
 * Reports whether a changed file can affect the wasm package.
 *
 * @param {string} file - Path of the changed file.
 * @returns {boolean} True for Rust sources and Cargo manifests or lockfiles.
 */
const isRustSource = (file) => /\.rs$|Cargo\.(toml|lock)$/.test(file)

/**
 * Builds the wasm package with wasm-pack, inheriting its console output.
 *
 * Side effects: spawns a `wasm-pack` process that writes to `outDir`.
 *
 * @param {object} options
 * @param {string} options.cwd - Directory of the crate to build.
 * @param {boolean} options.dev - Whether to make a dev build instead of a release build.
 * @param {string} options.target - wasm-pack output target, such as `web`.
 * @param {string} options.outDir - Output directory, relative to `cwd`.
 * @param {string} options.outName - Base name of the generated files.
 * @returns {Promise<void>} Resolves when the build succeeds. Rejects with an Error
 *     if wasm-pack can't be run or doesn't exit with code 0.
 */
function wasmPack({ cwd, dev, target, outDir, outName }) {
    const devArgs = dev ? ['--dev'] : []
    const args = ['build', ...devArgs, '--target', target, '--out-dir', outDir, '--out-name', outName]
    return new Promise((resolve, reject) => {
        const child = spawn('wasm-pack', args, { cwd, stdio: 'inherit' })
        child.on('error', (err) => reject(new Error(`couldn't run wasm-pack: ${err.message}`)))
        child.on('exit', (code) => (code === 0 ? resolve() : reject(new Error(`wasm-pack exited with code ${code}`))))
    })
}

/**
 * Keeps a dev server's wasm package up to date: rebuilds it and reloads the page
 * whenever a Rust source changes. Builds run one at a time, and changes made
 * mid-build trigger exactly one more build.
 */
class WasmPackWatcher {
    // First changed file not yet built
    #pending = null
    // Whether a build is running
    #building = false
    // Name of logger to show before logs
    #loggerRootName = 'wasm-pack'

    /**
     * Creates a watcher for a dev server.
     *
     * @param {import('vite').ViteDevServer} server - Dev server to watch and reload.
     * @param {string} packageName - Base name of the generated package files.
     */
    constructor(server, packageName) {
        this.server = server
        this.root = server.config.root
        this.logger = server.config.logger
        this.packageName = packageName
    }

    /**
     * Starts an initial build without waiting for it, then watches the Rust sources.
     *
     * Side effects: spawns wasm-pack and adds paths and a listener to the server's
     * file watcher.
     *
     * @returns {Promise<void>} Resolves once the watcher is set up.
     */
    async start() {
        this.#logInfo('Starting up...')
        this.#build()
        let absolutePaths = rustPaths.map((p) => path.resolve(this.root, p))
        this.server.watcher.add(absolutePaths)
        this.server.watcher.on('all', (event, file) => {
            if (event === 'addDir') return
            if (event === 'unlinkDir') return
            if (isRustSource(file)) this.#onChange(file)
        })
    }

    /**
     * Queues a rebuild for a changed file, starting one unless a build is running.
     *
     * Side effects: may rebuild the package and reload the page.
     *
     * @param {string} file - Path of the changed file.
     * @returns {Promise<void>} Resolves once no builds started by this call remain.
     */
    async #onChange(file) {
        this.#logInfo(`${file} changed`)
        this.#pending ??= file
        if (this.#building) return
        this.#building = true
        while (this.#pending) {
            this.#pending = null
            let buildSuccessful = await this.#build()
            if (buildSuccessful) this.#reload()
        }
        this.#building = false
    }

    /**
     * Runs a dev build and logs the outcome. Build errors are caught, not thrown.
     *
     * Side effects: rewrites the package in `pkg/`.
     *
     * @returns {Promise<boolean>} Whether the build succeeded.
     */
    async #build() {
        this.#logInfo('Starting build...')
        try {
            await wasmPack({ cwd: this.root, dev: true, target: 'web', outDir: 'pkg', outName: this.packageName })
            this.#logInfo('Build successful!')
            return true
        } catch (err) {
            // Keep serving, the next change triggers another build
            this.#logError(`${err.message}`)
            return false
        }
    }

    /**
     * Drops cached modules and tells the page to reload with the new package.
     *
     * Side effects: invalidates the module graph and sends a full reload to clients.
     *
     * @returns {void}
     */
    #reload() {
        this.#logInfo('Reload page')
        this.server.moduleGraph.invalidateAll()
        this.server.ws.send({ type: 'full-reload' })
    }

    /**
     * Logs a message at level info.
     *
     * @param {string} message - Text to log.
     * @returns {void}
     */
    #logInfo(message) {
        this.logger.info(`[${this.#loggerRootName}] ${message}`, { timestamp: true })
    }

    /**
     * Logs a message at level error.
     *
     * @param {string} message - Text to log.
     * @returns {void}
     */
    #logError(message) {
        this.logger.error(`[${this.#loggerRootName}] ${message}`, { timestamp: true })
    }
}

const wasmPackageName = 'qwarks_www'

/**
 * Plugin that builds a release wasm package before `vite build` bundles it.
 */
const buildPlugin = {
    name: 'wasm-pack-build',
    apply: 'build',
    /**
     * Builds the release package into `pkg/`.
     *
     * @returns {Promise<void>} Resolves when the build succeeds.
     * @throws {Error} If wasm-pack can't be run or fails, which fails the Vite build.
     */
    async buildStart() {
        await wasmPack({ cwd: this.environment.config.root, dev: false, target: 'web', outDir: 'pkg', outName: wasmPackageName })
    }
}

/**
 * Plugin that builds the wasm package when the dev server starts and rebuilds it
 * on changes.
 */
const watchPlugin = {
    name: 'wasm-pack-watch',
    apply: 'serve',
    /**
     * Starts a watcher for the dev server.
     *
     * @param {import('vite').ViteDevServer} server - The server being configured.
     * @returns {Promise<void>} Resolves once the watcher is set up.
     */
    async configureServer(server) {
        await new WasmPackWatcher(server, 'qwarks_www').start()
    }
}

/**
 * Creates the wasm-pack plugins for both `vite build` and the dev server.
 *
 * @returns {import('vite').Plugin[]} The build and watch plugins.
 */
export default function wasmPackPlugin() {
    return [buildPlugin, watchPlugin]
}
