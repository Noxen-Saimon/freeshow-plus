<script lang="ts">
    import Error from "../common/components/Error.svelte"
    import Auth from "./components/Auth.svelte"
    import Main from "./components/Main.svelte"
    import { translate } from "./util/helpers"
    import { initSocket } from "./util/socket"
    import { connectionState, dictionary, errors, isConnected, password } from "./util/stores"

    initSocket()
</script>

<Error errors={$errors} />

{#if $isConnected}
    <Main />
{:else if $password.required}
    <Auth />
{:else}
    <main class="connecting-screen">
        <div class="connecting-card" role="status" aria-live="polite">
            <span class="status-bar" class:offline={$connectionState === "disconnected"} aria-hidden="true"></span>
            <h1 class="connecting-title">FreeShow Remote</h1>
            <p class="connecting-sub">
                {$connectionState === "disconnected" ? "Koneksi ke PC terputus. Mencoba menyambung ulang..." : translate("remote.loading", $dictionary, "Menyambungkan ke PC...")}
            </p>
        </div>
    </main>
{/if}

<svelte:head>
    <style>
        :root {
            --primary: #242832;
            --primary-lighter: #2f3542;
            --primary-darker: #191923;
            --primary-darkest: #12121c;
            --text: #f0f0ff;
            --textInvert: #131313;
            --secondary: #f0008c;
            --secondary-opacity: rgba(240, 0, 140, 0.5);
            --secondary-text: #f0f0ff;
            --transparent: #232530;

            --accent: #90caf9;
            --connected: #22c55e;
            --disconnected: #b91c1c;
            --red: rgba(185, 28, 28, 0.35);
            --hover: rgba(255, 255, 255, 0.07);
            --focus: rgba(255, 255, 255, 0.14);
            --navigation-width: 300px;

            /* Carbon AMOLED Broadcast Deck tokens */
            --deck-bg: #000000;
            --deck-surface: #111111;
            --deck-elevated: #161616;
            --deck-hairline: #262626;
            --deck-border: #5e5e5e;
            --deck-text: #ffffff;
            --deck-muted: #a3a3a3;
            --deck-accent: #f5a623;
            --deck-accent-text: #000000;
            --deck-tally: #b91c1c;
            --deck-danger-bg: #991b1b;

            --font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen-Sans, Ubuntu, Cantarell, "Helvetica Neue", sans-serif;
            --font-mono: ui-monospace, "Cascadia Mono", "SFMono-Regular", Menlo, Consolas, monospace;
            --font-size: 1em;
        }

        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
            user-select: none;
            -webkit-tap-highlight-color: transparent;
        }

        html {
            height: 100%;
            height: 100dvh;
            font-family: var(--font-family);
            font-size: var(--font-size);
            background-color: #000000;
        }

        body {
            background-color: var(--primary);
            color: var(--text);
            font-family: inherit;
            font-size: inherit;
            height: 100%;
            height: 100dvh;
            display: flex;
            flex-direction: column;
            touch-action: manipulation;
            overflow: hidden;
        }

        a[href],
        button:not(:disabled),
        summary,
        select,
        label[for],
        [role="button"]:not([aria-disabled="true"]),
        [role="tab"]:not([aria-disabled="true"]) {
            cursor: pointer;
        }

        button:disabled,
        [aria-disabled="true"] {
            cursor: not-allowed;
        }

        :focus-visible {
            outline: 2px solid var(--deck-accent);
            outline-offset: 2px;
        }

        /* Lock pure carbon AMOLED tokens on phone (< 1000px), overriding desktop THEME_COLORS */
        @media screen and (max-width: 999px) {
            body {
                --primary: #000000;
                --primary-darker: #111111;
                --primary-darkest: #000000;
                --primary-lighter: #2e2e2e;
                --transparent: #111111;
                --text: #ffffff;
                --textInvert: #000000;
                --secondary: #f5a623;
                --secondary-opacity: rgba(245, 166, 35, 0.25);
                --secondary-text: #000000;
                --red: rgba(153, 27, 27, 0.4);
                --hover: rgba(255, 255, 255, 0.08);
                --focus: rgba(245, 166, 35, 0.16);

                background-color: #000000;
                color: #ffffff;
            }
        }

        @media (prefers-reduced-motion: reduce) {
            *,
            *::before,
            *::after {
                animation-duration: 0.01ms !important;
                animation-iteration-count: 1 !important;
                transition-duration: 0.01ms !important;
                scroll-behavior: auto !important;
            }
        }

        ::-webkit-scrollbar {
            width: 5px;
            height: 5px;
        }
        ::-webkit-scrollbar-track,
        ::-webkit-scrollbar-corner {
            background: transparent;
        }
        ::-webkit-scrollbar-thumb {
            background: rgba(255, 255, 255, 0.24);
            border-radius: 2px;
        }

        * {
            scrollbar-width: thin;
            scrollbar-color: rgba(255, 255, 255, 0.24) transparent;
        }

        h1 {
            color: var(--text);
            text-align: center;
            padding-bottom: 12px;
        }

        h2 {
            color: var(--text);
            text-align: center;
            font-size: 1.05em;
            padding: 0;
            width: 100%;
            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
            margin: 0;
        }

        .header {
            display: flex;
            justify-content: center;
            align-items: center;
            background-color: var(--primary-darker);
            color: var(--text);
            width: 100%;
            height: 48px;
            font-weight: 600;
            font-size: 0.98em;
        }

        .checkered {
            background: repeating-conic-gradient(rgba(90, 90, 90, 0.15) 0% 25%, transparent 0% 50%) 50% / 26px 26px;
        }
    </style>
</svelte:head>

<style>
    .connecting-screen {
        height: 100%;
        width: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        background: #000000;
        padding: 24px;
    }

    .connecting-card {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 10px;
        padding: 24px;
        border-radius: 4px;
        background: #111111;
        border: 1px solid #333333;
        width: min(320px, 100%);
    }

    .status-bar {
        width: 36px;
        height: 4px;
        background: #f5a623;
    }

    .status-bar.offline {
        background: #b91c1c;
    }

    .connecting-title {
        font-size: 1.05rem;
        font-weight: 700;
        color: #ffffff;
        padding: 0;
        text-align: left;
    }

    .connecting-sub {
        font-size: 0.9rem;
        color: #a3a3a3;
        line-height: 1.45;
    }
</style>
