<script lang="ts">
    import { getGroupName } from "../../../common/util/show"
    import { GetLayout } from "../../util/output"
    import { send } from "../../util/socket"
    import { _set, activeShow, activeTab, outLayout, outputMode, outShow, outSlide } from "../../util/stores"

    $: layout = $outShow ? GetLayout($outShow, $outLayout) : null
    $: _set("layout", layout)

    $: slides = $outShow?.slides || {}

    function selectLyricSlide(index: number) {
        if ($outShow?.id && $outShow.id !== "temp") {
            const layoutId = $outLayout || $outShow.settings?.activeLayout || ""
            send("API:index_select_slide", { showId: $outShow.id, layoutId, index })
            return
        }

        if ($outSlide !== null && index < $outSlide) send("API:previous_slide")
        else send("API:next_slide")
    }

    let lyricsScroll: HTMLElement | undefined
    $: if (lyricsScroll && $outSlide !== null && ($activeTab === "lyrics" || ($activeTab === "slide" && $outputMode === "lyrics"))) {
        const activeEl = lyricsScroll.querySelector(`[data-lyric-index="${$outSlide}"]`) as HTMLElement | null
        if (activeEl) {
            activeEl.scrollIntoView({ block: "center", behavior: "smooth" })
        }
    }

    function getName(group: string, layoutSlideId: string, index: number) {
        const refShow = $outShow || $activeShow
        const name = refShow ? getGroupName({ show: refShow, showId: refShow?.id || "" }, layoutSlideId, group, index, true) : ""
        return name || ""
    }
</script>

<div bind:this={lyricsScroll} class="lyrics">
    {#each layout || [] as layoutSlide, i (layoutSlide.id ? `${layoutSlide.id}-${i}` : `layout-${i}`)}
        {#if !layoutSlide.disabled}
            {@const isCurrent = $outSlide === i}
            {@const groupLabel = slides[layoutSlide.id]?.group === null ? "" : getName(slides[layoutSlide.id]?.group || "", layoutSlide.id, i)}
            <button type="button" class="lyric-card" class:active={isCurrent} data-lyric-index={i} on:click={() => selectLyricSlide(i)}>
                <div class="card-meta">
                    <span class="num">{i + 1}</span>
                    {#if groupLabel}
                        <span class="group-name">{groupLabel}</span>
                    {/if}
                    {#if isCurrent}
                        <span class="now-tag">TAYANG</span>
                    {/if}
                </div>

                {#each slides[layoutSlide.id]?.items || [] as item, itemIndex (item.id ? `${layoutSlide.id}-item-${item.id}` : `${layoutSlide.id}-item-${i}-${itemIndex}`)}
                    {#if item.lines}
                        <div class="lyric">
                            {#each item.lines as line, lineIndex (line.id ? `${layoutSlide.id}-line-${line.id}` : `${layoutSlide.id}-line-${i}-${lineIndex}`)}
                                <div class="break">
                                    {#each line.text || [] as text, textIndex (text.id ? `${layoutSlide.id}-text-${text.id}` : `${layoutSlide.id}-text-${i}-${textIndex}`)}
                                        <span>{@html text.value}</span>
                                    {/each}
                                </div>
                            {/each}
                        </div>
                    {/if}
                {/each}
            </button>
        {/if}
    {/each}
</div>

<style>
    .lyrics {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 8px;
        overflow-y: auto;
        overflow-x: hidden;
        padding: 10px 12px 16px;
        background: #000000;
        scroll-behavior: smooth;
        -webkit-overflow-scrolling: touch;
    }

    .lyric-card {
        display: flex;
        flex-direction: column;
        gap: 6px;
        width: 100%;
        padding: 12px 14px;
        border-radius: 12px;
        border: 1px solid #1b2230;
        background: #0b0e14;
        color: #cbd5e1;
        text-align: left;
        cursor: pointer;
        touch-action: manipulation;
        transition:
            border-color 140ms ease,
            background-color 140ms ease;
    }

    .lyric-card.active {
        background: #171306;
        border-color: #f59e0b;
        border-left-width: 4px;
        color: #ffffff;
    }

    .card-meta {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 0.74rem;
        font-weight: 700;
        color: #64748b;
    }

    .num {
        font-variant-numeric: tabular-nums;
        padding: 1px 6px;
        border-radius: 6px;
        background: #121721;
        color: #94a3b8;
    }

    .lyric-card.active .num {
        background: #f59e0b;
        color: #0a0c10;
    }

    .group-name {
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .now-tag {
        margin-left: auto;
        font-size: 0.65rem;
        font-weight: 800;
        letter-spacing: 0.06em;
        color: #fca5a5;
        background: rgba(127, 29, 29, 0.65);
        padding: 2px 7px;
        border-radius: 999px;
    }

    .lyric {
        font-size: 1.08rem;
        line-height: 1.5;
        font-weight: 500;
    }

    .lyric-card.active .lyric {
        font-weight: 700;
    }

    .lyric .break {
        margin-bottom: 2px;
    }
</style>
