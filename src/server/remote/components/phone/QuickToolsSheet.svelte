<script lang="ts">
    import { onDestroy, onMount } from "svelte"
    import Icon from "../../../common/components/Icon.svelte"
    import { dbToGain, formatDb, gainToDb, gainToSlider, MAX_DB, MIN_DB, sliderToGain } from "../../../common/util/dBUtils"
    import { formatTime, keysToID, sortByName, translate } from "../../util/helpers"
    import { send } from "../../util/socket"
    import { actions, activeTimers, audioChannelsData, audioRouting, dictionary, isCleared, outData, overlayCategories, overlays, quickToolsOpen, runningActions, timers } from "../../util/stores"

    type ToolTab = "overlays" | "timers" | "audio" | "actions"
    let activeTool: ToolTab = "overlays"
    let closeBtn: HTMLButtonElement | undefined

    let tick = 0
    let timerInterval: ReturnType<typeof setInterval> | null = null

    // Run 1s timer clock only while Timers tab is visible and timers are active
    $: {
        const needsTick = activeTool === "timers" && $activeTimers.length > 0
        if (needsTick && !timerInterval) {
            timerInterval = setInterval(() => tick++, 1000)
        } else if (!needsTick && timerInterval) {
            clearInterval(timerInterval)
            timerInterval = null
        }
    }

    onMount(() => {
        send("GET_OVERLAYS")
        send("GET_FUNCTIONS")
        send("GET_AUDIO_MIXER")
        send("API:get_cleared")
        closeBtn?.focus()
    })

    onDestroy(() => {
        if (timerInterval) clearInterval(timerInterval)
    })

    function close() {
        quickToolsOpen.set(false)
    }

    $: activeOverlayIds = $outData?.overlays || []
    $: overlayList = Object.entries($overlays || {})
        .map(([id, ov]: [string, any]) => ({ id, ...ov }))
        .filter((ov) => !$overlayCategories[ov.category || ""]?.isArchive)
        .sort((a, b) => (a.name || "").localeCompare(b.name || ""))

    function toggleOverlay(overlayId: string) {
        if (activeOverlayIds.includes(overlayId)) send("API:clear_overlay", { id: overlayId })
        else send("API:id_select_overlay", { id: overlayId })
        setTimeout(() => send("API:get_cleared"), 120)
    }

    function clearAllOverlays() {
        send("API:clear_overlays")
        setTimeout(() => send("API:get_cleared"), 120)
    }

    const typeOrder: Record<string, number> = { counter: 1, clock: 2, event: 3 }
    $: timerList = sortByName(keysToID($timers || {}), "name", true).sort((a: any, b: any) => (typeOrder[a.type] || 4) - (typeOrder[b.type] || 4))

    function getCurrentTimerValue(timer: any, _tick: number) {
        const active = $activeTimers.find((a) => a.id === timer.id)
        return active?.currentTime !== undefined ? active.currentTime : timer.start || 0
    }

    function playPauseTimer(timerId: string) {
        const active = $activeTimers.find((a) => a.id === timerId)
        if (active && !active.paused) send("API:id_pause_timer", { id: timerId })
        else send("API:id_start_timer", { id: timerId })
    }

    const resetTimer = (timerId: string) => send("API:id_stop_timer", { id: timerId })

    $: channels = $audioRouting?.channels || [{ id: "main", name: translate("audio.main", $dictionary, "Main Audio") }]

    const updateVolume = (channelId: string, gain: number) => send("API:change_volume", { channelId, volume: gain })
    const toggleMute = (channelId: string, currentMuted: boolean) => send("API:mute", { id: channelId, value: !currentMuted })

    function onSliderInput(channelId: string, e: Event) {
        const pos = parseFloat((e.target as HTMLInputElement).value) || 0
        const gain = pos >= 0.78 && pos <= 0.82 ? 1.0 : sliderToGain(pos)
        updateVolume(channelId, gain)
    }

    function adjustDb(channelId: string, currentGain: number, delta: number) {
        let currentDb = gainToDb(currentGain)
        if (currentDb === -Infinity || currentDb < MIN_DB) currentDb = MIN_DB
        updateVolume(channelId, dbToGain(Math.max(MIN_DB, Math.min(MAX_DB, currentDb + delta))))
    }

    function stopAllAudio() {
        send("API:clear_audio")
        setTimeout(() => send("API:get_cleared"), 120)
    }

    $: actionList = sortByName(keysToID($actions || {}), "name", true)
    const runAction = (id: string) => send("API:run_action", { id })
</script>

<div class="sheet-backdrop" on:click|self={close} role="presentation">
    <section class="sheet" role="dialog" aria-modal="true" aria-labelledby="tools-heading">
        <header class="sheet-header">
            <h2 id="tools-heading">Alat Cepat</h2>
            <button bind:this={closeBtn} type="button" class="close-btn" on:click={close} aria-label="Tutup alat cepat">
                <Icon id="close" size={1.15} white />
            </button>
        </header>

        <div class="tabs-bar" role="tablist" aria-label="Kategori alat cepat">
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

        <div class="sheet-body" role="tabpanel">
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
                            <button type="button" class="overlay-card" class:active aria-pressed={active} on:click={() => toggleOverlay(ov.id)}>
                                <span class="ov-name">{ov.name || translate("main.unnamed", $dictionary, "Tanpa Nama")}</span>
                                <span class="ov-status">{active ? "AKTIF" : "MATI"}</span>
                            </button>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Overlay di FreeShow. Buat Overlay di aplikasi PC untuk mengontrolnya dari sini.</p>
                {/if}
            {:else if activeTool === "timers"}
                {#if timerList.length}
                    <div class="stack">
                        {#each timerList as timer (timer.id)}
                            {@const activeEntry = $activeTimers.find((a) => a.id === timer.id)}
                            {@const isPlaying = timer.type === "counter" ? Boolean(activeEntry && !activeEntry.paused) : true}
                            {@const currentVal = getCurrentTimerValue(timer, tick)}
                            {@const remaining = Math.abs((timer.end || 0) - currentVal)}
                            {@const totalDuration = (timer.start || 0) > (timer.end || 0) ? timer.start || 0 : timer.end || 0}
                            <div class="timer-card" class:running={Boolean(activeEntry)}>
                                <div class="timer-top">
                                    <span class="timer-name">{timer.name || "Timer"}</span>
                                    <span class="timer-clock">{formatTime(timer.type === "counter" && timer.end !== undefined ? remaining : totalDuration)}</span>
                                </div>
                                {#if timer.type === "counter"}
                                    <div class="timer-actions">
                                        <button type="button" class="t-btn" class:playing={isPlaying} on:click={() => playPauseTimer(timer.id)}>
                                            <Icon id={isPlaying ? "pause" : "play"} size={1.1} />
                                            <span>{isPlaying ? "Pause" : "Mulai"}</span>
                                        </button>
                                        <button type="button" class="t-btn" disabled={!activeEntry} on:click={() => resetTimer(timer.id)}>
                                            <Icon id="stop" size={1.05} white />
                                            <span>Reset</span>
                                        </button>
                                    </div>
                                {/if}
                            </div>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Timer di FreeShow. Tambahkan Timer di PC untuk memulai hitung mundur dari HP.</p>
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
                                <label class="audio-name" for="vol-{channel.id}">{channel.name || channel.id}</label>
                                <span class="db-val">{formatDb(volumeVal)}</span>
                            </div>
                            <div class="audio-controls">
                                <button type="button" class="step-btn" on:click={() => adjustDb(channel.id, volumeVal, -1)} aria-label="Kurangi volume 1 dB">
                                    <Icon id="remove" size={1} white />
                                </button>
                                <input id="vol-{channel.id}" type="range" class="vol-slider" min="0" max="1" step="0.005" value={sliderPos} on:input={(e) => onSliderInput(channel.id, e)} />
                                <button type="button" class="step-btn" on:click={() => adjustDb(channel.id, volumeVal, 1)} aria-label="Tambah volume 1 dB">
                                    <Icon id="add" size={1} white />
                                </button>
                                <button type="button" class="mute-btn" class:muted={isMuted} aria-pressed={isMuted} on:click={() => toggleMute(channel.id, isMuted)} aria-label={isMuted ? "Aktifkan suara" : "Bisukan suara"}>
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
                                <Icon id="actions" size={1.1} white />
                                <span class="action-name">{action.name || translate("main.unnamed", $dictionary, "Aksi")}</span>
                                <span class="action-run">{running ? "AKTIF" : "JALANKAN"}</span>
                            </button>
                        {/each}
                    </div>
                {:else}
                    <p class="empty-msg">Belum ada Aksi di FreeShow. Buat Action di PC untuk memicunya dengan satu ketukan.</p>
                {/if}
            {/if}
        </div>
    </section>
</div>

<style>
    .sheet-backdrop {
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.82);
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
        background: #111111;
        border-top: 2px solid #5e5e5e;
        border-radius: 8px 8px 0 0;
        padding-bottom: max(14px, env(safe-area-inset-bottom, 0px));
        overflow: hidden;
    }

    .sheet-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 12px 14px 10px;
        border-bottom: 1px solid #262626;
    }

    .sheet-header h2 {
        font-size: 1rem;
        font-weight: 700;
        color: #ffffff;
        text-align: left;
    }

    .close-btn {
        width: 44px;
        height: 44px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #000000;
        color: #ffffff;
        flex-shrink: 0;
    }

    .close-btn :global(svg),
    .danger-wide :global(svg),
    .t-btn :global(svg),
    .step-btn :global(svg),
    .mute-btn :global(svg),
    .action-card :global(svg) {
        fill: currentColor !important;
    }

    .tabs-bar {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 6px;
        padding: 10px 14px;
        background: #000000;
        border-bottom: 1px solid #262626;
    }

    .seg-btn {
        min-height: 44px;
        padding: 0 6px;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #111111;
        color: #a3a3a3;
        font-size: 0.84rem;
        font-weight: 700;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 5px;
    }

    .seg-btn.active {
        background: #f5a623;
        border-color: #f5a623;
        color: #000000;
    }

    .pill {
        font-family: var(--font-mono);
        font-size: 0.72rem;
        font-variant-numeric: tabular-nums;
    }

    .sheet-body {
        flex: 1;
        overflow-y: auto;
        padding: 12px 14px;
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
        border-radius: 8px;
        border: 1px solid #b91c1c;
        background: #991b1b;
        color: #ffffff;
        font-size: 0.9rem;
        font-weight: 700;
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
        justify-content: space-between;
        gap: 8px;
        min-height: 68px;
        padding: 12px;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #000000;
        color: #ffffff;
        text-align: left;
    }

    .overlay-card.active {
        border-color: #f5a623;
        background: #1a1204;
    }

    .ov-name {
        font-size: 0.9rem;
        font-weight: 600;
        width: 100%;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .ov-status {
        font-family: var(--font-mono);
        font-size: 0.72rem;
        font-weight: 700;
        letter-spacing: 0.05em;
        color: #a3a3a3;
    }

    .overlay-card.active .ov-status {
        color: #f5a623;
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
        border-radius: 6px;
        border: 1px solid #333333;
        background: #000000;
    }

    .timer-card.running {
        border-color: #f5a623;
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
        color: #ffffff;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .timer-clock,
    .db-val {
        font-family: var(--font-mono);
        font-size: 1rem;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #f5a623;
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
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #161616;
        color: #ffffff;
        font-size: 0.88rem;
        font-weight: 700;
    }

    .t-btn.playing {
        border-color: #f5a623;
        background: #f5a623;
        color: #000000;
    }

    .t-btn:disabled {
        opacity: 0.35;
    }

    .audio-controls {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .step-btn,
    .mute-btn {
        width: 44px;
        height: 44px;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #161616;
        color: #ffffff;
        flex-shrink: 0;
    }

    .mute-btn.muted {
        background: #991b1b;
        border-color: #b91c1c;
    }

    .vol-slider {
        flex: 1;
        accent-color: #f5a623;
        height: 32px;
    }

    .action-card {
        display: flex;
        align-items: center;
        gap: 10px;
        min-height: 52px;
        padding: 10px 14px;
        border-radius: 6px;
        border: 1px solid #5e5e5e;
        background: #000000;
        color: #ffffff;
        text-align: left;
    }

    .action-card.running {
        border-color: #f5a623;
        background: #1a1204;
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
        font-family: var(--font-mono);
        font-size: 0.72rem;
        font-weight: 700;
        color: #f5a623;
    }

    .empty-msg {
        text-align: left;
        padding: 18px 8px;
        color: #a3a3a3;
        font-size: 0.9rem;
        line-height: 1.5;
    }
</style>
