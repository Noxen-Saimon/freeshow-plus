<script lang="ts">
    import Button from "../../../common/components/Button.svelte"
    import Center from "../../../common/components/Center.svelte"
    import Icon from "../../../common/components/Icon.svelte"
    import { translate } from "../../util/helpers"
    import { GetLayout, getNextSlide, nextSlide } from "../../util/output"
    import { send } from "../../util/socket"
    import { _set, dictionary, outLayout, outputMode, outShow, outSlide } from "../../util/stores"
    import Clear from "../show/Clear.svelte"
    import Slide from "../show/Slide.svelte"
    import Lyrics from "./Lyrics.svelte"

    let transition: any = { type: "fade", duration: 350 }

    $: slideNum = $outSlide ?? -1
    $: layout = $outShow ? GetLayout($outShow, $outLayout) : null
    $: _set("layout", layout)
    $: totalSlides = layout ? layout.length : 0
    $: hasNextPreview = Boolean($outLayout && nextSlide(layout, slideNum) && getNextSlide($outShow, slideNum, $outLayout))

    // Swipe gesture handling on Live preview (with vertical scroll & double-trigger protection)
    let touchStartX = 0
    let touchStartY = 0
    let suppressNextClick = false

    function onTouchStart(e: TouchEvent) {
        if (e.touches.length !== 1) return
        touchStartX = e.touches[0].clientX
        touchStartY = e.touches[0].clientY
    }

    function onTouchEnd(e: TouchEvent) {
        if (e.changedTouches.length !== 1) return
        const dx = e.changedTouches[0].clientX - touchStartX
        const dy = e.changedTouches[0].clientY - touchStartY

        if (Math.abs(dx) >= 48 && Math.abs(dx) > Math.abs(dy) * 1.35) {
            suppressNextClick = true
            setTimeout(() => (suppressNextClick = false), 300)
            if (dx < 0) send("API:next_slide")
            else send("API:previous_slide")
        }
    }

    function clickStage(e: MouseEvent) {
        if (suppressNextClick) return
        if (e.clientX < window.innerWidth / 3) send("API:previous_slide")
        else send("API:next_slide")
    }
</script>

{#if $outShow}
    <div class="slide-container">
        <div class="live-topbar">
            <div class="live-title-group">
                <span class="show-name">{$outShow.name || "Tayang Aktif"}</span>
                <span class="slide-counter">{slideNum < 0 ? 0 : slideNum + 1} / {totalSlides}</span>
            </div>

            <div class="mode-pills" role="tablist" aria-label="Mode tampilan Live">
                <button type="button" class="pill-btn" class:active={$outputMode === "slide"} on:click={() => _set("outputMode", "slide")}> Slide </button>
                <button type="button" class="pill-btn" class:active={$outputMode === "lyrics"} on:click={() => _set("outputMode", "lyrics")}> Lirik </button>
            </div>
        </div>

        {#if $outputMode === "lyrics"}
            <div class="lyrics-stage">
                <Lyrics />
            </div>
        {:else}
            <div class="outSlides" on:click={clickStage} on:touchstart={onTouchStart} on:touchend={onTouchEnd} role="presentation">
                <div class="preview-card live-card">
                    <div class="card-tag live">SEDANG TAYANG</div>
                    <div class="card-body">
                        <Slide outSlide={slideNum} {transition} />
                    </div>
                </div>

                <div class="preview-card next-card">
                    <div class="card-tag">BERIKUTNYA</div>
                    <div class="card-body">
                        {#if hasNextPreview}
                            <Slide outSlide={nextSlide(layout, slideNum) || 0} {transition} />
                        {:else}
                            <div class="end-state">{translate("remote.end", $dictionary, "Akhir slide")}</div>
                        {/if}
                    </div>
                </div>

                <p class="swipe-hint">Geser kiri/kanan atau tap layar untuk ganti slide</p>
            </div>
        {/if}

        <div class="controls-section">
            <div class="clear-wrap">
                <Clear outSlide={slideNum} on:clear={() => _set("activeTab", "show")} />
            </div>

            <div class="thumb-nav">
                <button type="button" class="nav-big prev" on:click={() => send("API:previous_slide")} aria-label="Slide sebelumnya">
                    <Icon id="previous" size={1.65} white />
                    <span>PREV</span>
                </button>

                <button type="button" class="nav-big next" on:click={() => send("API:next_slide")} aria-label="Slide berikutnya">
                    <span>NEXT</span>
                    <Icon id="next" size={1.65} />
                </button>
            </div>

            <div class="slide-progress desktop-only">
                <Button class="desktop-nav" on:click={() => send("API:previous_slide")} disabled={slideNum <= 0} variant="outlined" center compact>
                    <Icon id="previous" size={1.2} />
                </Button>
                <span class="counter">{slideNum + 1}/{totalSlides}</span>
                <Button class="desktop-nav" on:click={() => send("API:next_slide")} disabled={slideNum + 1 >= totalSlides} variant="outlined" center compact>
                    <Icon id="next" size={1.2} />
                </Button>
            </div>
        </div>
    </div>
{:else}
    <Center faded>
        <div class="empty-live">
            <p class="empty-title">{translate("remote.no_output", $dictionary, "Belum ada slide yang tayang")}</p>
            <p class="empty-sub">Pilih slide dari Project, Show, atau Alkitab untuk mulai menayangkan.</p>
            <button type="button" class="jump-btn" on:click={() => _set("activeTab", "project")}>Buka Project</button>
        </div>
    </Center>
{/if}

<style>
    .slide-container {
        display: flex;
        flex-direction: column;
        height: 100%;
        flex: 1;
        min-height: 0;
        background: #000000;
    }

    .live-topbar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 10px;
        padding: 8px 12px;
        background: #0b0e14;
        border-bottom: 1px solid #1b2230;
        flex-shrink: 0;
    }

    .live-title-group {
        display: flex;
        flex-direction: column;
        min-width: 0;
        gap: 2px;
    }

    .show-name {
        font-size: 0.92rem;
        font-weight: 700;
        color: #f4f6fa;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .slide-counter {
        font-size: 0.76rem;
        font-weight: 700;
        color: #f59e0b;
        font-variant-numeric: tabular-nums;
    }

    .mode-pills {
        display: inline-flex;
        padding: 3px;
        border-radius: 10px;
        background: #000000;
        border: 1px solid #1f2735;
        flex-shrink: 0;
    }

    .pill-btn {
        min-width: 56px;
        height: 32px;
        padding: 0 10px;
        border: none;
        border-radius: 7px;
        background: transparent;
        color: #8b95a7;
        font-size: 0.78rem;
        font-weight: 700;
        cursor: pointer;
    }

    .pill-btn.active {
        background: #1c2433;
        color: #f4f6fa;
    }

    .lyrics-stage {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .outSlides {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 10px 12px 6px;
        overflow: hidden;
        touch-action: pan-y;
    }

    .preview-card {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        border-radius: 12px;
        background: #0b0e14;
        border: 1px solid #1f2735;
        overflow: hidden;
    }

    .preview-card.live-card {
        flex: 1.25;
        border-color: #dc2626;
        box-shadow: 0 0 0 1px rgba(220, 38, 38, 0.25);
    }

    .preview-card.next-card {
        opacity: 0.85;
    }

    .card-tag {
        padding: 4px 10px;
        font-size: 0.66rem;
        font-weight: 800;
        letter-spacing: 0.08em;
        color: #94a3b8;
        background: #000000;
        border-bottom: 1px solid #1b2230;
        flex-shrink: 0;
    }

    .card-tag.live {
        color: #fca5a5;
        background: rgba(127, 29, 29, 0.45);
        border-bottom-color: rgba(220, 38, 38, 0.35);
    }

    .card-body {
        flex: 1;
        min-height: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        overflow: hidden;
    }

    .card-body :global(.main) {
        width: 100% !important;
        height: 100% !important;
    }

    .end-state {
        display: flex;
        align-items: center;
        justify-content: center;
        color: #64748b;
        font-size: 0.85rem;
        font-weight: 600;
    }

    .swipe-hint {
        text-align: center;
        font-size: 0.72rem;
        color: #64748b;
        flex-shrink: 0;
        padding-bottom: 2px;
    }

    .controls-section {
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 10px 12px 10px;
        background: #000000;
        border-top: 1px solid #1b2230;
        flex-shrink: 0;
    }

    .clear-wrap {
        width: 100%;
    }

    .thumb-nav {
        display: grid;
        grid-template-columns: 1fr 1.35fr;
        gap: 10px;
    }

    .nav-big {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 8px;
        min-height: 60px;
        border-radius: 14px;
        font-size: 0.96rem;
        font-weight: 800;
        letter-spacing: 0.05em;
        cursor: pointer;
        touch-action: manipulation;
        transition:
            transform 80ms ease,
            filter 120ms ease;
    }

    .nav-big:active {
        transform: scale(0.975);
    }

    .nav-big.prev {
        background: #0b0e14;
        border: 1.5px solid #263042;
        color: #f4f6fa;
    }

    .nav-big.next {
        background: #f59e0b;
        border: 1.5px solid #f59e0b;
        color: #0a0c10;
    }

    .nav-big.next :global(svg) {
        fill: #0a0c10 !important;
    }

    .empty-live {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 10px;
        padding: 24px;
        text-align: center;
    }

    .empty-title {
        font-size: 1rem;
        font-weight: 700;
        color: #e2e8f0;
    }

    .empty-sub {
        font-size: 0.85rem;
        color: #64748b;
        max-width: 260px;
        line-height: 1.45;
    }

    .jump-btn {
        margin-top: 6px;
        min-height: 44px;
        padding: 0 20px;
        border-radius: 12px;
        border: 1px solid #f59e0b;
        background: rgba(245, 158, 11, 0.14);
        color: #f59e0b;
        font-size: 0.9rem;
        font-weight: 700;
        cursor: pointer;
    }

    .desktop-only {
        display: none;
    }

    @media screen and (min-width: 1001px) {
        .outSlides {
            flex-direction: row;
        }
        .thumb-nav,
        .swipe-hint {
            display: none;
        }
        .desktop-only {
            display: flex;
        }
        .slide-progress {
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 12px;
        }
        .counter {
            font-size: 0.85em;
            font-weight: 700;
            font-variant-numeric: tabular-nums;
            color: white;
        }
    }
</style>
