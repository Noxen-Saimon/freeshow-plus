<script lang="ts">
    import { onDestroy, onMount } from "svelte"
    import { fade, fly } from "svelte/transition"
    import Icon from "../../../common/components/Icon.svelte"
    import { dbToGain, formatDb, gainToDb, gainToSlider, MAX_DB, MIN_DB, sliderToGain } from "../../../common/util/dBUtils"
    import { formatTime, keysToID, sortByName, translate } from "../../util/helpers"
    import { send } from "../../util/socket"
    import { actions, activeTimers, audioChannelsData, audioRouting, dictionary, isCleared, outData, overlayCategories, overlays, quickToolsOpen, runningActions, timers } from "../../util/stores"

    type ToolTab = "overlays" | "timers" | "audio" | "actions"
    let activeTool: ToolTab = "overlays"

    let tick = 0
    const interval = setInterval(() => {
        tick++
    }, 1000)

    onMount(() => {
        send("GET_OVERLAYS")
        send("GET_FUNCTIONS")
        send("GET_AUDIO_MIXER")
        send("API:get_cleared")
    })

    onDestroy(() => {
        clearInterval(interval)
    })

    function close() {
        quickToolsOpen.set(false)
    }

    // Overlays
    $: activeOverlayIds = $outData?.overlays || []
    $: overlayList = Object.entries($overlays || {})
        .map(([id, ov]: [string, any]) => ({ id, ...ov }))
        .filter((ov) => !$overlayCategories[ov.category || ""]?.isArchive)
        .sort((a, b) => (a.name || "").localeCompare(b.name || ""))

    function toggleOverlay(overlayId: string) {
        if (activeOverlayIds.includes(overlayId)) {
            send("API:clear_overlay", { id: overlayId })
        } else {
            send("API:id_select_overlay", { id: overlayId })
        }
        setTimeout(() => send("API:get_cleared"), 120)
    }

    function clearAllOverlays() {
        send("API:clear_overlays")
        setTimeout(() => send("API:get_cleared"), 120)
    }

    // Timers
    const typeOrder: Record<string, number> = { counter: 1, clock: 2, event: 3 }
    $: timerList = sortByName(keysToID($timers || {}), "name", true).sort((a: any, b: any) => (typeOrder[a.type] || 4) - (typeOrder[b.type] || 4))

    function getCurrentTimerValue(timer: any, _tick: number) {
        const active = $activeTimers.find((a) => a.id === timer.id)
        if (active?.currentTime !== undefined) return active.currentTime
        return timer.start || 0
    }

    function getTimeRemaining(timer: any, currentVal: number) {
        const end = timer.end || 0
        return Math.abs(end - currentVal)
    }

    function playPauseTimer(timerId: string) {
        const active = $activeTimers.find((a) => a.id === timerId)
        if (active && !active.paused) send("API:id_pause_timer", { id: timerId })
        else send("API:id_start_timer", { id: timerId })
    }

    function resetTimer(timerId: string) {
        send("API:id_stop_timer", { id: timerId })
    }

    // Audio
    $: channels = $audioRouting?.channels || [{ id: "main", name: translate("audio.main", $dictionary, "Main Audio") }]

    function updateVolume(channelId: string, gain: number) {
        send("API:change_volume", { channelId, volume: gain })
    }

    function toggleMute(channelId: string, currentMuted: boolean) {
        send("API:mute", { id: channelId, value: !currentMuted })
    }

    function onSliderInput(channelId: string, e: Event) {
        const target = e.target as HTMLInputElement
        const pos = parseFloat(target.value) || 0
        let gain = sliderToGain(pos)
        if (pos >= 0.78 && pos <= 0.82) gain = 1.0
        updateVolume(channelId, gain)
    }

    function adjustDb(channelId: string, currentGain: number, delta: number) {
        let currentDb = gainToDb(currentGain)
        if (currentDb === -Infinity || currentDb < MIN_DB) currentDb = MIN_DB
        const newDb = Math.max(MIN_DB, Math.min(MAX_DB, currentDb + delta))
        updateVolume(channelId, dbToGain(newDb))
    }

    function stopAllAudio() {
        send("API:clear_audio")
        setTimeout(() => send("API:get_cleared"), 120)
    }

    // Actions
    $: actionList = sortByName(keysToID($actions || {}), "name", true)

    function runAction(id: string) {
        send("API:run_action", { id })
    }
</script>

<div class="sheet-backdrop" transition:fade={{ duration: 150 }} on:click|self={close} role="presentation">
    <section class="sheet" transition:fly={{ y: 320, duration: 200 }} aria-label="Alat Cepat">
        <div class="handle-row">
            <span class="handle"></span>
        </div>

        <div class="sheet-header">
            <h3>Alat Cepat</h3>
            <button type="button" class="close-btn" on:click={close} aria-label="Tutup">
                <Icon id="close" size={1.2} white />
            </button>
        </div>

        <div class="tabs-bar" role="tablist">
            <button type="button" role="tab" aria-selected={activeTool === "overlays"} class="seg-btn" class:active={activeTool === "overlays"} on:click={() => (activeTool = "overlays")}>
                Overlays{#if activeOverlayIds.length}
                    <span class="pill">{activeOverlayIds.length}</span>{/if}
            </button>
            <button type="button" role="tab" aria-selected={activeTool === "timers"} class="seg-btn" class:active={activeTool === "timers"} on:click={() => (activeTool = "timers")}>
                Timers{#if $activeTimers.length}
                    <span class="pill">{$activeTimers.length}</span>{/if}
            </button>
            <button type="button" role="tab" aria-selected={activeTool === "audio"} class="seg-btn" class:active={activeTool === "audio"} on:click={() => (activeTool = "audio")}> Audio </button>
            <button type="button" role="tab" aria-selected={activeTool === "actions"} class="seg-btn" class:active={activeTool === "actions"} on:click={() => (activeTool = "actions")}> Aksi </button>
        </div>

        <div class="sheet-body">
            {#if activeTool === "overlays"}
                {#if activeOverlayIds.length > 0}
                    <button type="button" class="danger-wide" on:click={clearAllOverlays}>
                        <Icon id="clear" size={1.1} white />
                        <span>Hapus Semua Overlay ({activeOverlayIds.length})</span>
                    </button>
                {/if}

                {#if overlayList.length}
                    <div class="overlay-grid">
                        {#each overlayList as ov (ov.id)}
                            {@const active = activeOverlayIds.includes(ov.id)}
                            <button type="button" class="overlay-card" class:active on:click={() => toggleOverlay(ov.id)}>
                                <span class="ov-swatch" style="background: {ov.color || '#334155'};"></span>
                                <span class="ov-name">{ov.name || translate("main.unnamed", $dictionary, "Tanpa Nama")}</span>
                                <span class="ov-status">{active ? "AKTIF" : "OFF"}</span>
                            </button>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Overlay di FreeShow.</p>
                {/if}
            {:else if activeTool === "timers"}
                {#if timerList.length}
                    <div class="stack">
                        {#each timerList as timer (timer.id)}
                            {@const activeEntry = $activeTimers.find((a) => a.id === timer.id)}
                            {@const isPlaying = timer.type === "counter" ? Boolean(activeEntry && !activeEntry.paused) : true}
                            {@const currentVal = getCurrentTimerValue(timer, tick)}
                            {@const remaining = getTimeRemaining(timer, currentVal)}
                            {@const isCountdown = (timer.start || 0) > (timer.end || 0)}
                            {@const totalDuration = isCountdown ? timer.start || 0 : timer.end || 0}
                            <div class="timer-card" class:running={Boolean(activeEntry)}>
                                <div class="timer-top">
                                    <span class="timer-name">{timer.name || "Timer"}</span>
                                    <span class="timer-clock">{formatTime(timer.type === "counter" && timer.end !== undefined ? remaining : totalDuration)}</span>
                                </div>
                                {#if timer.type === "counter"}
                                    <div class="timer-actions">
                                        <button type="button" class="t-btn" class:playing={isPlaying} on:click={() => playPauseTimer(timer.id)}>
                                            <Icon id={isPlaying ? "pause" : "play"} size={1.1} white />
                                            <span>{isPlaying ? "Pause" : "Mulai"}</span>
                                        </button>
                                        <button type="button" class="t-btn secondary" disabled={!activeEntry} on:click={() => resetTimer(timer.id)}>
                                            <Icon id="stop" size={1.05} white />
                                            <span>Reset</span>
                                        </button>
                                    </div>
                                {/if}
                            </div>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Timer di FreeShow.</p>
                {/if}
            {:else if activeTool === "audio"}
                {#if !$isCleared.audio}
                    <button type="button" class="danger-wide" on:click={stopAllAudio}>
                        <Icon id="stop" size={1.1} white />
                        <span>Hentikan Semua Audio</span>
                    </button>
                {/if}

                <div class="stack">
                    {#each channels as channel (channel.id)}
                        {@const channelData = $audioChannelsData[channel.id] || {}}
                        {@const rawVolume = Number(channelData.volume ?? 1)}
                        {@const volumeVal = rawVolume > 5 ? rawVolume / 100 : rawVolume}
                        {@const sliderPos = gainToSlider(volumeVal)}
                        {@const isMuted = !!channelData.isMuted}
                        <div class="audio-card">
                            <div class="audio-top">
                                <span class="audio-name">{channel.name || channel.id}</span>
                                <span class="db-val">{formatDb(volumeVal)}</span>
                            </div>
                            <div class="audio-controls">
                                <button type="button" class="step-btn" on:click={() => adjustDb(channel.id, volumeVal, -1)} aria-label="Kurangi 1 dB">
                                    <Icon id="remove" size={1} white />
                                </button>
                                <input type="range" class="vol-slider" min="0" max="1" step="0.005" value={sliderPos} on:input={(e) => onSliderInput(channel.id, e)} />
                                <button type="button" class="step-btn" on:click={() => adjustDb(channel.id, volumeVal, 1)} aria-label="Tambah 1 dB">
                                    <Icon id="add" size={1} white />
                                </button>
                                <button type="button" class="mute-btn" class:muted={isMuted} on:click={() => toggleMute(channel.id, isMuted)} aria-label={isMuted ? "Unmute" : "Mute"}>
                                    <Icon id={isMuted ? "muted" : "volume"} size={1.1} white />
                                </button>
                            </div>
                        </div>
                    {/each}
                </div>
            {:else if activeTool === "actions"}
                {#if actionList.length}
                    <div class="stack">
                        {#each actionList as action (action.id)}
                            {@const running = $runningActions.includes(action.id)}
                            <button type="button" class="action-card" class:running on:click={() => runAction(action.id)}>
                                <Icon id="actions" size={1.15} white />
                                <span class="action-name">{action.name || translate("main.unnamed", $dictionary, "Aksi")}</span>
                                <span class="action-run">{running ? "JALAN" : "JALANKAN"}</span>
                            </button>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Aksi di FreeShow.</p>
                {/if}
            {/if}
        </div>
    </section>
</div>

<style>
    .sheet-backdrop {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.78);
        display: flex;
        align-items: flex-end;
        justify-content: center;
        z-index: 100;
    }

    .sheet {
        width: 100%;
        max-width: 560px;
        max-height: 78dvh;
        display: flex;
        flex-direction: column;
        background: #0b0e14;
        border-top: 1px solid #263042;
        border-radius: 20px 20px 0 0;
        padding-bottom: max(14px, env(safe-area-inset-bottom, 0px));
        overflow: hidden;
    }

    .handle-row {
        display: flex;
        justify-content: center;
        padding: 10px 0 4px;
    }

    .handle {
        width: 40px;
        height: 4px;
        border-radius: 99px;
        background: #334155;
    }

    .sheet-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 4px 16px 10px;
    }

    .sheet-header h3 {
        font-size: 1.05rem;
        font-weight: 700;
        color: #f4f6fa;
    }

    .close-btn {
        width: 38px;
        height: 38px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        border-radius: 10px;
        border: 1px solid #263042;
        background: #121721;
        color: #f4f6fa;
        cursor: pointer;
    }

    .close-btn :global(svg),
    .danger-wide :global(svg),
    .t-btn :global(svg),
    .step-btn :global(svg),
    .mute-btn :global(svg),
    .action-card :global(svg) {
        fill: #f4f6fa !important;
    }

    .tabs-bar {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 6px;
        padding: 0 14px 12px;
    }

    .seg-btn {
        min-height: 40px;
        padding: 0 8px;
        border-radius: 10px;
        border: 1px solid #1f2735;
        background: #000000;
        color: #94a3b8;
        font-size: 0.82rem;
        font-weight: 700;
        cursor: pointer;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 4px;
    }

    .seg-btn.active {
        background: #f59e0b;
        border-color: #f59e0b;
        color: #0a0c10;
    }

    .pill {
        font-size: 0.7rem;
        padding: 1px 5px;
        border-radius: 999px;
        background: rgba(0, 0, 0, 0.25);
        font-variant-numeric: tabular-nums;
    }

    .sheet-body {
        flex: 1;
        overflow-y: auto;
        padding: 0 14px 10px;
        display: flex;
        flex-direction: column;
        gap: 10px;
    }

    .danger-wide {
        width: 100%;
        min-height: 46px;
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 8px;
        border-radius: 12px;
        border: 1px solid #b91c1c;
        background: #7f1d1d;
        color: #ffffff;
        font-size: 0.9rem;
        font-weight: 700;
        cursor: pointer;
    }

    .overlay-grid {
        display: grid;
        grid-template-columns: repeat(2, 1fr);
        gap: 8px;
    }

    .overlay-card {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 6px;
        min-height: 68px;
        padding: 12px;
        border-radius: 12px;
        border: 1px solid #1f2735;
        background: #000000;
        color: #f4f6fa;
        text-align: left;
        cursor: pointer;
    }

    .overlay-card.active {
        border-color: #22c55e;
        background: rgba(34, 197, 94, 0.12);
    }

    .ov-swatch {
        width: 24px;
        height: 4px;
        border-radius: 99px;
    }

    .ov-name {
        font-size: 0.88rem;
        font-weight: 600;
        width: 100%;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .ov-status {
        font-size: 0.68rem;
        font-weight: 800;
        letter-spacing: 0.06em;
        color: #64748b;
    }

    .overlay-card.active .ov-status {
        color: #22c55e;
    }

    .stack {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .timer-card,
    .audio-card {
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 12px 14px;
        border-radius: 12px;
        border: 1px solid #1f2735;
        background: #000000;
    }

    .timer-card.running {
        border-color: rgba(245, 158, 11, 0.55);
    }

    .timer-top,
    .audio-top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }

    .timer-name,
    .audio-name {
        font-size: 0.92rem;
        font-weight: 600;
        color: #f4f6fa;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .timer-clock,
    .db-val {
        font-size: 1rem;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #f59e0b;
    }

    .timer-actions {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 8px;
    }

    .t-btn {
        min-height: 44px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 6px;
        border-radius: 10px;
        border: 1px solid #263042;
        background: #121721;
        color: #f4f6fa;
        font-size: 0.86rem;
        font-weight: 700;
        cursor: pointer;
    }

    .t-btn.playing {
        border-color: #22c55e;
        background: rgba(34, 197, 94, 0.16);
    }

    .t-btn:disabled {
        opacity: 0.35;
        pointer-events: none;
    }

    .audio-controls {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .step-btn,
    .mute-btn {
        width: 40px;
        height: 40px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        border-radius: 10px;
        border: 1px solid #263042;
        background: #121721;
        cursor: pointer;
        flex-shrink: 0;
    }

    .mute-btn.muted {
        background: #7f1d1d;
        border-color: #b91c1c;
    }

    .vol-slider {
        flex: 1;
        accent-color: #f59e0b;
        height: 28px;
    }

    .action-card {
        display: flex;
        align-items: center;
        gap: 10px;
        min-height: 52px;
        padding: 10px 14px;
        border-radius: 12px;
        border: 1px solid #1f2735;
        background: #000000;
        color: #f4f6fa;
        text-align: left;
        cursor: pointer;
    }

    .action-card.running {
        border-color: #22c55e;
        background: rgba(34, 197, 94, 0.12);
    }

    .action-name {
        flex: 1;
        font-size: 0.92rem;
        font-weight: 600;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .action-run {
        font-size: 0.7rem;
        font-weight: 800;
        letter-spacing: 0.05em;
        color: #f59e0b;
    }

    .action-card.running .action-run {
        color: #22c55e;
    }

    .empty-msg {
        text-align: center;
        padding: 28px 16px;
        color: #64748b;
        font-size: 0.9rem;
    }
</style>
