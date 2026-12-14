import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';
import svgLoader from 'vite-svg-loader';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
        overrides: [{ files: ['**/*.vue'], options: { tabWidth: 2 } }],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue(),
        svgLoader({
            defaultImport: 'url',
            svgoConfig: {
                multipass: true,
                // SVGO 3 drops viewBox by default, which stops the SVG from scaling with CSS.
                plugins: [{ name: 'preset-default', params: { overrides: { removeViewBox: false } } }],
            },
        }),
        tailwindcss(),
    ]),
    server: {
        // In Docker, laravel-vite-plugin listens on 0.0.0.0 and points the browser at localhost.
        host: process.env.LARAVEL_SAIL ? undefined : 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
