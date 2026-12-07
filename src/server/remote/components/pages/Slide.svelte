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

    let transition: any = { type: "fade", duration: 250 }

    $: slideNum = $outSlide ?? -1
    $: layout = $outShow ? GetLayout($outShow, $outLayout) : null
    $: _set("layout", layout)
    $: totalSlides = layout ? layout.length : 0
    $: counterDisplay = `${String(slideNum < 0 ? 0 : slideNum + 1).padStart(2, "0")} / ${String(totalSlides).padStart(2, "0")}`
    $: hasNextPreview = Boolean($outLayout && nextSlide(layout, slideNum) && getNextSlide($outShow, slideNum, $outLayout))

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
            setTimeout(() => (suppressNextClick = false), 280)
            if (dx < 0) send("API:next_slide")
            else send("API:previous_slide")
        }
    }

    function clickStage(e: MouseEvent) {
        if (suppressNextClick) return
        if (e.clientX < window.innerWidth / 3) send("API:previous_slide")
        else send("API:next_slide")
    }

    function onStageKeydown(e: KeyboardEvent) {
        if (e.key === "ArrowRight" || e.key === "Enter" || e.key === " ") {
            e.preventDefault()
            send("API:next_slide")
        } else if (e.key === "ArrowLeft") {
            e.preventDefault()
            send("API:previous_slide")
        }
    }
</script>

{#if $outShow}
    <div class="slide-container">
        <div class="live-topbar">
            <div class="live-title-group">
                <span class="show-name">{$outShow.name || "Tayang Aktif"}</span>
                <span class="slide-counter">{counterDisplay}</span>
            </div>

            <div class="mode-pills" role="tablist" aria-label="Mode tampilan Live">
                <button type="button" role="tab" aria-selected={$outputMode === "slide"} class="pill-btn" class:active={$outputMode === "slide"} on:click={() => _set("outputMode", "slide")}> Slide </button>
                <button type="button" role="tab" aria-selected={$outputMode === "lyrics"} class="pill-btn" class:active={$outputMode === "lyrics"} on:click={() => _set("outputMode", "lyrics")}> Lirik </button>
            </div>
        </div>

        {#if $outputMode === "lyrics"}
            <div class="lyrics-stage">
                <Lyrics />
            </div>
        {:else}
            <div class="outSlides" role="button" tabindex="0" aria-label="Monitor slide aktif. Tap kanan atau geser kiri untuk slide berikutnya, tap kiri atau geser kanan untuk sebelumnya." on:click={clickStage} on:keydown={onStageKeydown} on:touchstart={onTouchStart} on:touchend={onTouchEnd}>
                <div class="monitor program">
                    <div class="monitor-bar program-bar">
                        <span>PROGRAM</span>
                        <span class="mon-index">{counterDisplay}</span>
                    </div>
                    <div class="monitor-body">
                        <Slide outSlide={slideNum} {transition} />
                    </div>
                </div>

                <div class="monitor preview">
                    <div class="monitor-bar">
                        <span>PREVIEW</span>
                        <span class="mon-index">NEXT</span>
                    </div>
                    <div class="monitor-body">
                        {#if hasNextPreview}
                            <Slide outSlide={nextSlide(layout, slideNum) || 0} {transition} />
                        {:else}
                            <div class="end-state">{translate("remote.end", $dictionary, "Akhir slide")}</div>
                        {/if}
                    </div>
                </div>

                <p class="swipe-hint">Geser kiri/kanan di monitor atau gunakan tombol bawah</p>
            </div>
        {/if}

        <div class="controls-section">
            <div class="clear-wrap">
                <Clear outSlide={slideNum} on:clear={() => _set("activeTab", "show")} />
            </div>

            <div class="thumb-nav">
                <button type="button" class="nav-big prev" on:click={() => send("API:previous_slide")} aria-label="Slide sebelumnya">
                    <Icon id="previous" size={1.6} white />
                    <span>PREV</span>
                </button>

                <button type="button" class="nav-big next" on:click={() => send("API:next_slide")} aria-label="Slide berikutnya">
                    <span>NEXT</span>
                    <Icon id="next" size={1.6} />
                </button>
            </div>

            <div class="slide-progress desktop-only">
                <Button class="desktop-nav" on:click={() => send("API:previous_slide")} disabled={slideNum <= 0} variant="outlined" center compact>
                    <Icon id="previous" size={1.2} />
                </Button>
                <span class="counter">{counterDisplay}</span>
                <Button class="desktop-nav" on:click={() => send("API:next_slide")} disabled={slideNum + 1 >= totalSlides} variant="outlined" center compact>
                    <Icon id="next" size={1.2} />
                </Button>
            </div>
        </div>
    </div>
{:else}
    <Center>
        <div class="empty-live">
            <p class="empty-title">{translate("remote.no_output", $dictionary, "Belum ada slide yang tayang")}</p>
            <p class="empty-sub">Buka Project atau Show lalu ketuk slide pertama untuk mulai menayangkan ke layar proyektor.</p>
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
        background: #111111;
        border-bottom: 1px solid #262626;
        flex-shrink: 0;
    }

    .live-title-group {
        display: flex;
        flex-direction: column;
        min-width: 0;
        gap: 2px;
    }

    .show-name {
        font-size: 0.94rem;
        font-weight: 700;
        color: #ffffff;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .slide-counter {
        font-family: var(--font-mono);
        font-size: 0.78rem;
        font-weight: 700;
        color: #f5a623;
        font-variant-numeric: tabular-nums;
    }

    .mode-pills {
        display: inline-flex;
        padding: 2px;
        border-radius: 6px;
        background: #000000;
        border: 1px solid #5e5e5e;
        flex-shrink: 0;
        gap: 2px;
    }

    .pill-btn {
        min-width: 58px;
        min-height: 38px;
        padding: 0 10px;
        border: none;
        border-radius: 4px;
        background: transparent;
        color: #a3a3a3;
        font-size: 0.82rem;
        font-weight: 700;
    }

    .pill-btn.active {
        background: #f5a623;
        color: #000000;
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

    .monitor {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        border-radius: 4px;
        background: #000000;
        border: 1px solid #333333;
        overflow: hidden;
    }

    .monitor.program {
        flex: 1.3;
        border: 2px solid #b91c1c;
    }

    .monitor-bar {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 4px 10px;
        font-family: var(--font-mono);
        font-size: 0.7rem;
        font-weight: 700;
        letter-spacing: 0.06em;
        color: #a3a3a3;
        background: #111111;
        border-bottom: 1px solid #262626;
        flex-shrink: 0;
    }

    .monitor-bar.program-bar {
        color: #ffffff;
        background: #991b1b;
        border-bottom-color: #b91c1c;
    }

    .mon-index {
        font-variant-numeric: tabular-nums;
    }

    .monitor-body {
        flex: 1;
        min-height: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        overflow: hidden;
        background: #000000;
    }

    .monitor-body :global(.main) {
        width: 100% !important;
        height: 100% !important;
    }

    .end-state {
        display: flex;
        align-items: center;
        justify-content: center;
        color: #a3a3a3;
        font-size: 0.88rem;
        font-weight: 600;
    }

    .swipe-hint {
        text-align: center;
        font-size: 0.78rem;
        color: #a3a3a3;
        flex-shrink: 0;
        padding-bottom: 2px;
    }

    .controls-section {
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 10px 12px;
        background: #000000;
        border-top: 1px solid #262626;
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
        border-radius: 12px;
        font-size: 0.96rem;
        font-weight: 800;
        letter-spacing: 0.04em;
        touch-action: manipulation;
    }

    .nav-big:active {
        transform: scale(0.98);
    }

    .nav-big.prev {
        background: #161616;
        border: 1px solid #5e5e5e;
        color: #ffffff;
    }

    .nav-big.prev :global(svg) {
        fill: #ffffff !important;
    }

    .nav-big.next {
        background: #f5a623;
        border: 1px solid #f5a623;
        color: #000000;
    }

    .nav-big.next :global(svg) {
        fill: #000000 !important;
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
        color: #ffffff;
    }

    .empty-sub {
        font-size: 0.88rem;
        color: #a3a3a3;
        max-width: 280px;
        line-height: 1.5;
    }

    .jump-btn {
        margin-top: 8px;
        min-height: 46px;
        padding: 0 22px;
        border-radius: 10px;
        border: none;
        background: #f5a623;
        color: #000000;
        font-size: 0.92rem;
        font-weight: 700;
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
            font-family: var(--font-mono);
            font-size: 0.88em;
            font-weight: 700;
            font-variant-numeric: tabular-nums;
            color: #ffffff;
        }
    }
</style>
