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
        activeEl?.scrollIntoView({ block: "center", behavior: "auto" })
    }

    function getName(group: string, layoutSlideId: string, index: number) {
        const refShow = $outShow || $activeShow
        return refShow ? getGroupName({ show: refShow, showId: refShow?.id || "" }, layoutSlideId, group, index, true) || "" : ""
    }
</script>

<div bind:this={lyricsScroll} class="cue-sheet">
    {#each layout || [] as layoutSlide, i (layoutSlide.id ? `${layoutSlide.id}-${i}` : `layout-${i}`)}
        {#if !layoutSlide.disabled}
            {@const isCurrent = $outSlide === i}
            {@const groupLabel = slides[layoutSlide.id]?.group === null ? "" : getName(slides[layoutSlide.id]?.group || "", layoutSlide.id, i)}
            <button type="button" class="cue-row" class:active={isCurrent} aria-current={isCurrent ? "true" : undefined} data-lyric-index={i} on:click={() => selectLyricSlide(i)}>
                <div class="cue-index" aria-hidden="true">
                    <span>{String(i + 1).padStart(2, "0")}</span>
                </div>

                <div class="cue-body">
                    {#if groupLabel || isCurrent}
                        <div class="cue-meta">
                            {#if groupLabel}
                                <span class="group-name">{groupLabel}</span>
                            {/if}
                            {#if isCurrent}
                                <span class="now-tag">TAYANG</span>
                            {/if}
                        </div>
                    {/if}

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
                </div>
            </button>
        {/if}
    {/each}
</div>

<style>
    .cue-sheet {
        flex: 1;
        display: flex;
        flex-direction: column;
        overflow-y: auto;
        overflow-x: hidden;
        background: #000000;
        -webkit-overflow-scrolling: touch;
    }

    .cue-row {
        display: grid;
        grid-template-columns: 46px 1fr;
        width: 100%;
        padding: 0;
        border: none;
        border-bottom: 1px solid #262626;
        background: #000000;
        color: #d4d4d4;
        text-align: left;
        touch-action: manipulation;
        content-visibility: auto;
        contain-intrinsic-size: 80px;
    }

    .cue-row:hover {
        background: #0d0d0d;
    }

    .cue-row.active {
        background: #140f04;
        color: #ffffff;
    }

    .cue-index {
        display: flex;
        align-items: flex-start;
        justify-content: center;
        padding-top: 14px;
        border-right: 1px solid #262626;
        font-family: var(--font-mono);
        font-size: 0.82rem;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
        color: #a3a3a3;
    }

    .cue-row.active .cue-index {
        background: #f5a623;
        border-right-color: #f5a623;
        color: #000000;
    }

    .cue-body {
        display: flex;
        flex-direction: column;
        gap: 5px;
        padding: 12px 14px;
        min-width: 0;
    }

    .cue-meta {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }

    .group-name {
        font-family: var(--font-mono);
        font-size: 0.74rem;
        font-weight: 700;
        color: #a3a3a3;
        letter-spacing: 0.04em;
        text-transform: uppercase;
    }

    .cue-row.active .group-name {
        color: #f5a623;
    }

    .now-tag {
        font-family: var(--font-mono);
        font-size: 0.68rem;
        font-weight: 700;
        letter-spacing: 0.05em;
        color: #ffffff;
        background: #b91c1c;
        padding: 1px 6px;
        border-radius: 3px;
    }

    .lyric {
        font-size: 1.06rem;
        line-height: 1.48;
        font-weight: 500;
    }

    .cue-row.active .lyric {
        font-weight: 700;
    }

    .lyric .break {
        margin-bottom: 2px;
    }
</style>
