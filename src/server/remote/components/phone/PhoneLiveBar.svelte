<script lang="ts">
    import Icon from "../../../common/components/Icon.svelte"
    import { GetLayout } from "../../util/output"
    import { send } from "../../util/socket"
    import { _set, activeShow, activeTab, isCleared, outLayout, outShow, outSlide } from "../../util/stores"

    $: isViewingLiveShow = $activeTab === "show" && Boolean($activeShow?.id && $activeShow.id === $outShow?.id)
    $: visible = !$isCleared.all && $activeTab !== "slide" && !isViewingLiveShow
    $: layout = $outShow ? GetLayout($outShow, $outLayout || $outShow?.settings?.activeLayout || "") : null
    $: totalSlides = layout ? layout.length : 0
    $: slideNum = $outSlide ?? -1
    $: counterText = totalSlides > 0 && slideNum >= 0 ? `${slideNum + 1}/${totalSlides}` : ""
    $: titleText = $outShow?.name || "Output Sedang Tayang"

    function openLive() {
        _set("activeTab", "slide")
    }

    function prev() {
        send("API:previous_slide")
    }

    function next() {
        send("API:next_slide")
    }

    function clearAll() {
        send("API:clear_all")
        send("API:get_cleared")
    }
</script>

{#if visible}
    <div class="live-bar" role="region" aria-label="Kontrol Live Cepat">
        <button type="button" class="live-info" on:click={openLive} title="Buka layar Live">
            <span class="live-dot" aria-hidden="true"></span>
            <div class="text-col">
                <span class="live-title">{titleText}</span>
                <span class="live-meta">
                    LIVE{#if counterText}
                        · <span class="tabular">{counterText}</span>{/if}
                </span>
            </div>
        </button>

        <div class="live-actions">
            <button type="button" class="act-btn" on:click={prev} aria-label="Slide sebelumnya" title="Sebelumnya">
                <Icon id="previous" size={1.35} white />
            </button>
            <button type="button" class="act-btn primary" on:click={next} aria-label="Slide berikutnya" title="Berikutnya">
                <Icon id="next" size={1.35} />
            </button>
            <button type="button" class="act-btn danger" on:click={clearAll} aria-label="Clear semua output" title="Clear All">
                <Icon id="clear" size={1.2} white />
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
        padding: 7px 10px;
        background: #0b0e14;
        border-top: 1px solid #1f2735;
        border-left: 3px solid #ef4444;
        flex-shrink: 0;
        z-index: 15;
    }

    .live-info {
        display: flex;
        align-items: center;
        gap: 10px;
        min-width: 0;
        flex: 1;
        padding: 4px 2px;
        background: transparent;
        border: none;
        color: #f4f6fa;
        text-align: left;
        cursor: pointer;
        touch-action: manipulation;
    }

    .live-dot {
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: #ef4444;
        flex-shrink: 0;
        box-shadow: 0 0 0 3px rgba(239, 68, 68, 0.25);
    }

    .text-col {
        display: flex;
        flex-direction: column;
        min-width: 0;
        gap: 1px;
    }

    .live-title {
        font-size: 0.88rem;
        font-weight: 700;
        color: #f4f6fa;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .live-meta {
        font-size: 0.72rem;
        font-weight: 700;
        letter-spacing: 0.04em;
        color: #fca5a5;
    }

    .tabular {
        font-variant-numeric: tabular-nums;
        color: #cbd5e1;
    }

    .live-actions {
        display: flex;
        align-items: center;
        gap: 6px;
        flex-shrink: 0;
    }

    .act-btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 44px;
        height: 44px;
        border-radius: 10px;
        border: 1px solid #263042;
        background: #121721;
        color: #f4f6fa;
        cursor: pointer;
        touch-action: manipulation;
        transition:
            transform 90ms ease,
            background-color 120ms ease;
    }

    .act-btn:active {
        transform: scale(0.95);
    }

    .act-btn.primary {
        background: #f59e0b;
        border-color: #f59e0b;
        color: #0a0c10;
    }

    .act-btn.primary :global(svg) {
        fill: #0a0c10 !important;
    }

    .act-btn.danger {
        background: #7f1d1d;
        border-color: #b91c1c;
        color: #ffffff;
    }
</style>
