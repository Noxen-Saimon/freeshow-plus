<script lang="ts">
    import { createEventDispatcher } from "svelte"
    import Icon from "../../../common/components/Icon.svelte"
    import { isCleared } from "../../util/stores"

    export let active: string
    export let disabled: Record<string, any> = {}

    const dispatch = createEventDispatcher<{ double: string }>()

    const navItems = [
        { id: "project", label: "Project", icon: "project" },
        { id: "show", label: "Show", icon: "show" },
        { id: "slide", label: "Live", icon: "live" },
        { id: "scripture", label: "Alkitab", icon: "scripture" },
        { id: "shows", label: "Cari", icon: "search" }
    ]

    function selectTab(id: string) {
        if (!disabled[id]) return
        if (active === id) {
            dispatch("double", id)
            return
        }
        active = id
    }
</script>

<nav class="phone-nav" aria-label="Navigasi Remote">
    {#each navItems as item (item.id)}
        {@const isActive = active === item.id}
        {@const isDisabled = !disabled[item.id]}
        {@const showLiveDot = item.id === "slide" && !$isCleared.all}
        <button type="button" class="nav-item" class:active={isActive} disabled={isDisabled} aria-current={isActive ? "page" : undefined} on:click={() => selectTab(item.id)}>
            <span class="indicator" aria-hidden="true"></span>
            <span class="icon-wrap">
                <Icon id={item.icon} size={1.35} />
                {#if showLiveDot}
                    <span class="live-badge" aria-hidden="true"></span>
                {/if}
            </span>
            <span class="label">{item.label}</span>
        </button>
    {/each}
</nav>

<style>
    .phone-nav {
        display: grid;
        grid-template-columns: repeat(5, 1fr);
        background: #000000;
        border-top: 1px solid #1b2230;
        padding: 4px 4px max(6px, env(safe-area-inset-bottom, 0px));
        gap: 2px;
        flex-shrink: 0;
        z-index: 20;
        touch-action: manipulation;
    }

    .nav-item {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 3px;
        min-height: 54px;
        padding: 6px 2px 4px;
        background: transparent;
        border: none;
        border-radius: 10px;
        color: #7c879b;
        cursor: pointer;
        touch-action: manipulation;
        transition:
            color 120ms ease,
            background-color 120ms ease;
    }

    .nav-item :global(svg) {
        fill: currentColor !important;
        transition: transform 120ms ease;
    }

    .nav-item.active {
        color: #f59e0b;
        background: rgba(245, 158, 11, 0.1);
    }

    .nav-item.active :global(svg) {
        transform: translateY(-1px);
    }

    .nav-item:disabled {
        opacity: 0.3;
        pointer-events: none;
    }

    .nav-item:active:not(:disabled) {
        background: rgba(255, 255, 255, 0.06);
    }

    .indicator {
        position: absolute;
        top: 0;
        left: 24%;
        right: 24%;
        height: 2.5px;
        border-radius: 0 0 4px 4px;
        background: transparent;
    }

    .nav-item.active .indicator {
        background: #f59e0b;
    }

    .icon-wrap {
        position: relative;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        height: 24px;
    }

    .live-badge {
        position: absolute;
        top: -1px;
        right: -5px;
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: #ef4444;
        border: 1.5px solid #000000;
    }

    .label {
        font-size: 0.69rem;
        font-weight: 600;
        line-height: 1.1;
        letter-spacing: 0.01em;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        max-width: 100%;
    }
</style>
