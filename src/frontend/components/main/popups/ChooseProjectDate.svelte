<script lang="ts">
    import { popupData } from "../../../stores"
    import MaterialMultiChoice from "../../inputs/MaterialMultiChoice.svelte"

    $: todayPreview = $popupData?.todayPreview || ""
    $: sundayPreview = $popupData?.sundayPreview || ""
    $: sundayLabel = $popupData?.sundayLabel || "Untuk Hari Minggu"

    $: options = [
        { id: "today", name: "Pribadi (Hari Ini)", icon: "project", tip: todayPreview },
        { id: "sunday", name: sundayLabel, icon: "calendar", tip: sundayPreview }
    ]

    function selectOption(id: string) {
        popupData.set({ id: "choose_project_date", value: id })
    }
</script>

<MaterialMultiChoice {options} on:click={(e) => selectOption(e.detail)} />
