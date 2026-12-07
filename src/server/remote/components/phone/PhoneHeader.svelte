<script lang="ts">
    import Icon from "../../../common/components/Icon.svelte"
    import { activeTab, activeTimers, connectionState, isCleared, outData, quickToolsOpen } from "../../util/stores"
    import { toggleWakeLock, wakeLockActive, wakeLockSupported } from "../../util/wakeLock"

    const TAB_TITLES: Record<string, string> = {
        project: "Project",
        show: "Show",
        slide: "Live Console",
        scripture: "Alkitab",
        shows: "Cari Lagu & Show"
    }

    $: pageTitle = TAB_TITLES[$activeTab] || "FreeShow Remote"
    $: activeOverlayCount = ($outData?.overlays || []).length
    $: runningTimerCount = ($activeTimers || []).filter((t: any) => !t?.paused).length
    $: activeToolsCount = activeOverlayCount + runningTimerCount
    $: isOnAir = !$isCleared.all
</script>

<header class="phone-header">
    <div class="left">
        <span class="conn-dot" class:connected={$connectionState === "connected"} class:reconnecting={$connectionState === "reconnecting"} class:disconnected={$connectionState === "disconnected"} title={$connectionState === "connected" ? "Terhubung ke PC" : $connectionState === "reconnecting" ? "Menyambungkan ulang..." : "Terputus"}></span>

        <div class="title-wrap">
            <span class="title">
                {#if $connectionState === "reconnecting"}
                    Menyambung ulang...
                {:else if $connectionState === "disconnected"}
                    Koneksi terputus
                {:else}
                    {pageTitle}
                {/if}
            </span>
            {#if isOnAir}
                <span class="on-air-pill">ON AIR</span>
            {/if}
        </div>
    </div>

    <div class="right">
        {#if $wakeLockSupported}
            <button type="button" class="hdr-btn" class:active={$wakeLockActive} on:click={toggleWakeLock} aria-label={$wakeLockActive ? "Matikan layar tetap menyala" : "Aktifkan layar tetap menyala"} title={$wakeLockActive ? "Layar anti-sleep: AKTIF" : "Layar anti-sleep: MATI"}>
                <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true">
                    <path
                        d="M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zm0-5a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0V3a1 1 0 0 1 1-1zm0 16a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0v-2a1 1 0 0 1 1-1zm9-7a1 1 0 1 1 0 2h-2a1 1 0 1 1 0-2h2zM5 11a1 1 0 1 1 0 2H3a1 1 0 1 1 0-2h2zm13.36-5.36a1 1 0 0 1 0 1.41l-1.41 1.42a1 1 0 1 1-1.42-1.42l1.42-1.41a1 1 0 0 1 1.41 0zM8.47 16.95a1 1 0 0 1 0 1.41l-1.42 1.42a1 1 0 1 1-1.41-1.42l1.41-1.41a1 1 0 0 1 1.42 0zm9.89 1.41a1 1 0 0 1-1.41 0l-1.42-1.41a1 1 0 1 1 1.42-1.42l1.41 1.42a1 1 0 0 1 0 1.41zM8.47 7.05a1 1 0 0 1-1.42 0L5.64 5.64a1 1 0 1 1 1.41-1.42l1.42 1.42a1 1 0 0 1 0 1.41z"
                    />
                </svg>
            </button>
        {/if}

        <button type="button" class="hdr-btn tools-btn" class:has-active={activeToolsCount > 0} on:click={() => quickToolsOpen.set(true)} aria-label="Alat Cepat (Overlays, Timers, Audio)" title="Alat Cepat">
            <Icon id="options" size={1.1} white />
            <span class="tools-label">Alat</span>
            {#if activeToolsCount > 0}
                <span class="badge">{activeToolsCount}</span>
            {/if}
        </button>
    </div>
</header>

<style>
    .phone-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
        min-height: calc(48px + env(safe-area-inset-top, 0px));
        padding: env(safe-area-inset-top, 0px) 12px 0 14px;
        background: #000000;
        border-bottom: 1px solid #1b2230;
        flex-shrink: 0;
        z-index: 20;
    }

    .left {
        display: flex;
        align-items: center;
        gap: 10px;
        min-width: 0;
        flex: 1;
    }

    .conn-dot {
        width: 9px;
        height: 9px;
        border-radius: 50%;
        flex-shrink: 0;
        background: #64748b;
    }

    .conn-dot.connected {
        background: #22c55e;
        box-shadow: 0 0 0 3px rgba(34, 197, 94, 0.2);
    }

    .conn-dot.reconnecting {
        background: #f59e0b;
        animation: blink 1.1s ease-in-out infinite;
    }

    .conn-dot.disconnected {
        background: #ef4444;
    }

    .title-wrap {
        display: flex;
        align-items: center;
        gap: 8px;
        min-width: 0;
    }

    .title {
        font-size: 0.96rem;
        font-weight: 700;
        color: #f4f6fa;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        letter-spacing: -0.01em;
    }

    .on-air-pill {
        flex-shrink: 0;
        font-size: 0.65rem;
        font-weight: 800;
        letter-spacing: 0.06em;
        color: #ffffff;
        background: #dc2626;
        padding: 2px 7px;
        border-radius: 999px;
    }

    .right {
        display: flex;
        align-items: center;
        gap: 6px;
        flex-shrink: 0;
    }

    .hdr-btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 5px;
        min-width: 38px;
        height: 36px;
        padding: 0 10px;
        border-radius: 10px;
        border: 1px solid #1f2735;
        background: #0b0e14;
        color: #94a3b8;
        font-size: 0.8rem;
        font-weight: 600;
        cursor: pointer;
        touch-action: manipulation;
        transition:
            background-color 120ms ease,
            border-color 120ms ease,
            color 120ms ease;
    }

    .hdr-btn:active {
        background: #171e2b;
    }

    .hdr-btn.active {
        color: #f59e0b;
        border-color: rgba(245, 158, 11, 0.45);
        background: rgba(245, 158, 11, 0.12);
    }

    .tools-btn {
        color: #e2e8f0;
    }

    .tools-btn.has-active {
        border-color: rgba(34, 197, 94, 0.5);
        background: rgba(34, 197, 94, 0.12);
    }

    .tools-label {
        line-height: 1;
    }

    .badge {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        min-width: 18px;
        height: 18px;
        padding: 0 5px;
        border-radius: 999px;
        background: #22c55e;
        color: #05140a;
        font-size: 0.7rem;
        font-weight: 800;
        font-variant-numeric: tabular-nums;
    }

    @keyframes blink {
        0%,
        100% {
            opacity: 1;
        }
        50% {
            opacity: 0.3;
        }
    }
</style>
