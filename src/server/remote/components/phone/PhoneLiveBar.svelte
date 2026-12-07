<script lang="ts">
    import Icon from "../../../common/components/Icon.svelte"
    import { GetLayout } from "../../util/output"
    import { send } from "../../util/socket"
    import { _set, activeShow, activeTab, isCleared, outLayout, outShow, outSlide } from "../../util/stores"

    $: isViewingLiveShow = $activeTab === "show" && Boolean($activeShow?.id && $activeShow.id === $outShow?.id)
    $: visible = !$isCleared.all && $activeTab !== "slide" && !isViewingLiveShow

    // Compute layout only while the mini-bar is actually mounted
    $: layout = visible && $outShow ? GetLayout($outShow, $outLayout || $outShow?.settings?.activeLayout || "") : null
    $: totalSlides = layout ? layout.length : 0
    $: slideNum = $outSlide ?? -1
    $: counterText = totalSlides > 0 && slideNum >= 0 ? `${String(slideNum + 1).padStart(2, "0")}/${String(totalSlides).padStart(2, "0")}` : ""
    $: titleText = $outShow?.name || "Output Aktif"

    const openLive = () => _set("activeTab", "slide")
    const prev = () => send("API:previous_slide")
    const next = () => send("API:next_slide")
    const clearAll = () => {
        send("API:clear_all")
        send("API:get_cleared")
    }
</script>

{#if visible}
    <div class="live-bar" role="region" aria-label="Kontrol Live Cepat">
        <button type="button" class="live-info" on:click={openLive} title="Buka layar Live">
            <span class="tally-chip">
                <span>LIVE</span>
                {#if counterText}<span>{counterText}</span>{/if}
            </span>
            <span class="live-title">{titleText}</span>
        </button>

        <div class="live-actions">
            <button type="button" class="act-btn" on:click={prev} aria-label="Slide sebelumnya">
                <Icon id="previous" size={1.3} white />
            </button>
            <button type="button" class="act-btn primary" on:click={next} aria-label="Slide berikutnya">
                <Icon id="next" size={1.3} />
            </button>
            <button type="button" class="act-btn danger" on:click={clearAll} aria-label="Clear semua output">
                <Icon id="clear" size={1.15} white />
            </button>
        </div>
    </div>
{/if}

<style>
    .live-bar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
        padding: 8px 10px;
        background: #111111;
        border-top: 1px solid #333333;
        flex-shrink: 0;
        z-index: 15;
    }

    .live-info {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 3px;
        min-width: 0;
        flex: 1;
        min-height: 44px;
        justify-content: center;
        padding: 2px 4px;
        background: transparent;
        border: none;
        color: #ffffff;
        text-align: left;
        touch-action: manipulation;
    }

    .tally-chip {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        font-family: var(--font-mono);
        font-size: 0.72rem;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        letter-spacing: 0.04em;
        color: #ffffff;
        background: #b91c1c;
        padding: 1px 7px;
        border-radius: 3px;
    }

    .live-title {
        font-size: 0.9rem;
        font-weight: 700;
        color: #ffffff;
        width: 100%;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .live-actions {
        display: flex;
        align-items: center;
        gap: 8px;
        flex-shrink: 0;
    }

    .act-btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 44px;
        height: 44px;
        border-radius: 8px;
        border: 1px solid #5e5e5e;
        background: #161616;
        color: #ffffff;
        touch-action: manipulation;
    }

    .act-btn:active {
        transform: scale(0.96);
    }

    .act-btn :global(svg) {
        fill: #ffffff !important;
    }

    .act-btn.primary {
        background: #f5a623;
        border-color: #f5a623;
        color: #000000;
    }

    .act-btn.primary :global(svg) {
        fill: #000000 !important;
    }

    .act-btn.danger {
        background: #991b1b;
        border-color: #b91c1c;
        color: #ffffff;
    }
</style>
