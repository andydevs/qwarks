/**
 * @file Vite plugins that build the wasm package with wasm-pack, and rebuild it
 * when Rust sources change under the dev server.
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
 * @returns {boolean} True for Rust sources and Cargo manifest or lock files.
 */
const isRustSource = (file) => /\.rs$|Cargo\.(toml|lock)$/.test(file)

/**
 * Builds the wasm package with `wasm-pack build`.
 *
 * Side effects: spawns a wasm-pack process, which writes into `outDir`.
 *
 * @param {object} options - Build options.
 * @param {string} options.cwd - Directory of the crate to build.
 * @param {boolean} options.dev - Whether to make a development build.
 * @param {string} options.target - wasm-pack `--target` value.
 * @param {string} options.outDir - Output directory, relative to `cwd`.
 * @param {string} options.outName - Base name of the generated files.
 * @returns {Promise<void>} Resolves when the build succeeds.
 * @throws {Error} Rejects if wasm-pack can't be run or exits with a non-zero code.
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

// Keeps a dev server's wasm package up to date: rebuilds it and reloads the
// page whenever a Rust source changes. Builds run one at a time, and changes
// made mid-build trigger exactly one more build.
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
     * @param {import('vite').ViteDevServer} server - The dev server to watch with and reload.
     * @param {string} packageName - Base name of the generated package files.
     */
    constructor(server, packageName) {
        this.server = server
        this.root = server.config.root
        this.logger = server.config.logger
        this.packageName = packageName
    }

    /**
     * Starts a first build, without waiting for it, and watches the Rust sources.
     *
     * Side effects: adds paths and a listener to the server's file watcher.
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
     * Side effects: runs builds and reloads the page after each successful one.
     *
     * @param {string} file - Path of the changed file.
     * @returns {Promise<void>} Resolves when no more changes are pending, or at once
     * if a build was already running.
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
     * Runs a dev build and logs the outcome.
     *
     * Side effects: writes the wasm package into `pkg/`.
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
     * Side effects: invalidates the module graph and sends a full reload.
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
     * @param {string} message - The message to log.
     * @returns {void}
     */
    #logInfo(message) {
        this.logger.info(`[${this.#loggerRootName}] ${message}`, { timestamp: true })
    }

    /**
     * Logs a message at level error.
     *
     * @param {string} message - The message to log.
     * @returns {void}
     */
    #logError(message) {
        this.logger.error(`[${this.#loggerRootName}] ${message}`, { timestamp: true })
    }
}

const wasmPackageName = 'qwarks_www'

// Builds the wasm package with wasm-pack before `vite build` bundles it
const buildPlugin = {
    name: 'wasm-pack-build',
    apply: 'build',
    /**
     * Makes a release build before bundling.
     *
     * @returns {Promise<void>} Resolves when the build succeeds.
     * @throws {Error} If wasm-pack can't be run or fails.
     */
    async buildStart() {
        await wasmPack({ cwd: this.environment.config.root, dev: false, target: 'web', outDir: 'pkg', outName: wasmPackageName })
    }
}

// Builds the wasm package when the dev server starts and rebuilds it on changes
const watchPlugin = {
    name: 'wasm-pack-watch',
    apply: 'serve',
    /**
     * Starts a watcher on the dev server.
     *
     * @param {import('vite').ViteDevServer} server - The dev server.
     * @returns {Promise<void>} Resolves once the watcher is set up.
     */
    async configureServer(server) {
        await new WasmPackWatcher(server, 'qwarks_www').start()
    }
}

/**
 * Creates the wasm-pack plugins.
 *
 * @returns {import('vite').Plugin[]} The build plugin and the dev-server watch plugin.
 */
export default function wasmPackPlugin() {
    return [buildPlugin, watchPlugin]
}
