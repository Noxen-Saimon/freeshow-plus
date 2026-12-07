<script lang="ts">
    import Icon from "../../../common/components/Icon.svelte"
    import { activeTab, activeTimers, connectionState, isCleared, outData, quickToolsOpen } from "../../util/stores"
    import { toggleWakeLock, wakeLockActive, wakeLockSupported } from "../../util/wakeLock"

    const TAB_TITLES: Record<string, string> = {
        project: "Project",
        show: "Show",
        slide: "Live",
        scripture: "Alkitab",
        shows: "Cari"
    }

    $: pageTitle = TAB_TITLES[$activeTab] || "Remote"
    $: activeToolsCount = ($outData?.overlays?.length || 0) + ($activeTimers || []).filter((t: any) => !t?.paused).length
    $: isOnAir = !$isCleared.all
</script>

<header class="phone-header">
    <div class="left">
        <h1 class="title">
            {#if $connectionState === "reconnecting"}
                Menyambung ulang...
            {:else if $connectionState === "disconnected"}
                Terputus
            {:else}
                {pageTitle}
            {/if}
        </h1>
        {#if isOnAir}
            <span class="tally" role="status">ON AIR</span>
        {/if}
    </div>

    <div class="right">
        {#if $wakeLockSupported}
            <button type="button" class="hdr-btn" class:active={$wakeLockActive} on:click={toggleWakeLock} aria-pressed={$wakeLockActive} aria-label={$wakeLockActive ? "Matikan layar tetap menyala" : "Aktifkan layar tetap menyala"} title={$wakeLockActive ? "Layar tetap menyala: aktif" : "Layar tetap menyala: mati"}>
                <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true">
                    <path
                        d="M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zm0-5a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0V3a1 1 0 0 1 1-1zm0 16a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0v-2a1 1 0 0 1 1-1zm9-7a1 1 0 1 1 0 2h-2a1 1 0 1 1 0-2h2zM5 11a1 1 0 1 1 0 2H3a1 1 0 1 1 0-2h2zm13.36-5.36a1 1 0 0 1 0 1.41l-1.41 1.42a1 1 0 1 1-1.42-1.42l1.42-1.41a1 1 0 0 1 1.41 0zM8.47 16.95a1 1 0 0 1 0 1.41l-1.42 1.42a1 1 0 1 1-1.41-1.42l1.41-1.41a1 1 0 0 1 1.42 0zm9.89 1.41a1 1 0 0 1-1.41 0l-1.42-1.41a1 1 0 1 1 1.42-1.42l1.41 1.42a1 1 0 0 1 0 1.41zM8.47 7.05a1 1 0 0 1-1.42 0L5.64 5.64a1 1 0 1 1 1.41-1.42l1.42 1.42a1 1 0 0 1 0 1.41z"
                    />
                </svg>
            </button>
        {/if}

        <button type="button" class="hdr-btn tools-btn" on:click={() => quickToolsOpen.set(true)} aria-label="Buka alat cepat: overlays, timers, audio">
            <Icon id="options" size={1.05} white />
            <span>Alat</span>
            {#if activeToolsCount > 0}
                <span class="count">{activeToolsCount}</span>
            {/if}
        </button>
    </div>
</header>

<style>
    .phone-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 10px;
        min-height: calc(50px + env(safe-area-inset-top, 0px));
        padding: env(safe-area-inset-top, 0px) 12px 0 14px;
        background: #000000;
        border-bottom: 1px solid #262626;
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

    .title {
        margin: 0;
        padding: 0;
        font-size: 1rem;
        font-weight: 700;
        color: #ffffff;
        text-align: left;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        letter-spacing: -0.01em;
    }

    .tally {
        flex-shrink: 0;
        font-family: var(--font-mono);
        font-size: 0.7rem;
        font-weight: 700;
        letter-spacing: 0.06em;
        color: #ffffff;
        background: #b91c1c;
        padding: 3px 7px;
        border-radius: 3px;
    }

    .right {
        display: flex;
        align-items: center;
        gap: 8px;
        flex-shrink: 0;
    }

    .hdr-btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 6px;
        min-width: 44px;
        min-height: 44px;
        padding: 0 10px;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #111111;
        color: #ffffff;
        font-size: 0.84rem;
        font-weight: 600;
        touch-action: manipulation;
    }

    .hdr-btn:hover {
        background: #1c1c1c;
    }

    .hdr-btn:active {
        background: #262626;
    }

    .hdr-btn.active {
        background: #111111;
        border-color: #f5a623;
        color: #f5a623;
    }

    .tools-btn :global(svg) {
        fill: currentColor !important;
    }

    .count {
        font-family: var(--font-mono);
        font-size: 0.75rem;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        padding: 1px 5px;
        border-radius: 3px;
        background: #f5a623;
        color: #000000;
    }
</style>
