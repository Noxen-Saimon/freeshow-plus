<script lang="ts">
    import { popupData } from "../../../stores"
    import MaterialMultiChoice from "../../inputs/MaterialMultiChoice.svelte"

    $: todayPreview = $popupData?.todayPreview || ""
    $: sundayPreview = $popupData?.sundayPreview || ""

    $: options = [
        { id: "today", name: "Pribadi (Hari Ini)", icon: "project", tip: todayPreview },
        { id: "sunday", name: "Untuk Hari Minggu", icon: "calendar", tip: sundayPreview }
    ]

    function selectOption(id: string) {
        popupData.set({ id: "choose_project_date", value: id })
    }
</script>

<MaterialMultiChoice {options} on:click={(e) => selectOption(e.detail)} />
