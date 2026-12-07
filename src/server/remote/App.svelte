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
    <div class="connecting-screen">
        <div class="connecting-card">
            <span class="pulse-dot" class:offline={$connectionState === "disconnected"}></span>
            <p class="connecting-title">FreeShow Remote</p>
            <p class="connecting-sub">
                {$connectionState === "disconnected" ? "Menghubungkan ulang ke PC..." : translate("remote.loading", $dictionary, "Menghubungkan...")}
            </p>
        </div>
    </div>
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
            --disconnected: #ef4444;

            --red: rgba(239, 68, 68, 0.25);

            --hover: rgba(255, 255, 255, 0.06);
            --focus: rgba(255, 255, 255, 0.12);

            --navigation-width: 300px;

            /* True AMOLED Stage Console tokens (used on phone < 1000px & Auth) */
            --amoled-bg: #000000;
            --amoled-surface: #0b0e14;
            --amoled-elevated: #121721;
            --amoled-border: #1f2735;
            --amoled-border-strong: #2d3748;
            --amoled-text: #f4f6fa;
            --amoled-muted: #8b95a7;
            --amoled-accent: #f59e0b;
            --amoled-accent-dim: rgba(245, 158, 11, 0.16);
            --amoled-accent-text: #0a0c10;
            --amoled-danger: #ef4444;
            --amoled-danger-bg: #7f1d1d;
            --amoled-danger-dim: rgba(239, 68, 68, 0.16);
            --amoled-success: #22c55e;
            --amoled-success-dim: rgba(34, 197, 94, 0.16);

            --font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen-Sans, Ubuntu, Cantarell, "Helvetica Neue", sans-serif;
            --font-size: 1em;
        }

        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
            user-select: none;
            -webkit-tap-highlight-color: transparent;

            outline-offset: -3px;
            outline-color: var(--secondary);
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
            transition: background-color 0.25s;

            font-family: inherit;
            font-size: inherit;

            height: 100%;
            height: 100dvh;
            display: flex;
            flex-direction: column;
            touch-action: manipulation;
            overflow: hidden;
        }

        /* Lock True AMOLED Pure Black palette on phones (< 1000px), overriding desktop THEME_COLORS on :root */
        @media screen and (max-width: 999px) {
            body {
                --primary: #000000;
                --primary-darker: #0b0e14;
                --primary-darkest: #000000;
                --primary-lighter: #1f2735;
                --transparent: #0b0e14;
                --text: #f4f6fa;
                --textInvert: #0a0c10;
                --secondary: #f59e0b;
                --secondary-opacity: rgba(245, 158, 11, 0.28);
                --secondary-text: #0a0c10;
                --red: rgba(239, 68, 68, 0.22);
                --hover: rgba(255, 255, 255, 0.06);
                --focus: rgba(245, 158, 11, 0.14);

                background-color: #000000;
                color: #f4f6fa;
            }
        }

        /* Subtle dark scrollbar */
        ::-webkit-scrollbar {
            width: 5px;
            height: 5px;
        }
        ::-webkit-scrollbar-track,
        ::-webkit-scrollbar-corner {
            background: transparent;
        }
        ::-webkit-scrollbar-thumb {
            background: rgba(255, 255, 255, 0.18);
            border-radius: 99px;
        }
        ::-webkit-scrollbar-thumb:hover {
            background: rgba(255, 255, 255, 0.32);
        }

        * {
            scrollbar-width: thin;
            scrollbar-color: rgba(255, 255, 255, 0.18) transparent;
        }

        h1 {
            color: var(--secondary);
            text-align: center;
            padding-bottom: 16px;
        }

        h2 {
            color: var(--text);
            text-align: center;
            font-size: 1.15em;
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

            height: 52px;
            font-weight: 600;
            font-size: 1em;
        }

        .checkered {
            background: repeating-conic-gradient(rgba(70, 70, 80, 0.12) 0% 25%, transparent 0% 50%) 50% / 26px 26px;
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
        align-items: center;
        gap: 12px;
        padding: 28px 32px;
        border-radius: 16px;
        background: #0b0e14;
        border: 1px solid #1f2735;
        min-width: 240px;
    }

    .pulse-dot {
        width: 12px;
        height: 12px;
        border-radius: 50%;
        background: #f59e0b;
        animation: pulse-ring 1.5s ease-in-out infinite;
    }

    .pulse-dot.offline {
        background: #ef4444;
    }

    .connecting-title {
        font-size: 1.05rem;
        font-weight: 700;
        color: #f4f6fa;
        letter-spacing: 0.01em;
    }

    .connecting-sub {
        font-size: 0.88rem;
        color: #8b95a7;
        text-align: center;
    }

    @keyframes pulse-ring {
        0%,
        100% {
            opacity: 1;
            transform: scale(1);
        }
        50% {
            opacity: 0.45;
            transform: scale(0.85);
        }
    }
</style>
