<script lang="ts">
    import VexTmOptions from '../components/VexTmOptions.svelte';
    import ObsOptions from '../components/ObsOptions.svelte';
    import { Accordion, AccordionItem } from 'flowbite-svelte';
    import ConnectionStatus from '$lib/status';
    import ConnectionStatusIcon from '../components/ConnectionStatusIcon.svelte';
    import { getConfig } from '$lib/config.svelte';
    import FieldAssociations from '../components/FieldAssociations.svelte';
    import DisplayModeAssociations from '../components/DisplayModeAssociations.svelte';

    let tmConnectionStatus = $state(ConnectionStatus.Disconnected);
    let obsConnectionStatus = $state(ConnectionStatus.Disconnected);


    const config = getConfig();
</script>

<main class="p-4 pt-2">
    <Accordion multiple>
        <AccordionItem open>
            {#snippet header()}
                <span class="flex">
                    VEX TM Connection
                    <ConnectionStatusIcon
                        connectionStatus={tmConnectionStatus}
                    />
                </span>
            {/snippet}
            <VexTmOptions bind:connectionStatus={tmConnectionStatus} />
        </AccordionItem>

        <AccordionItem open>
            {#snippet header()}
                <span class="flex">
                    OBS Connection
                    <ConnectionStatusIcon
                        connectionStatus={obsConnectionStatus}
                    />
                </span>
            {/snippet}
            <ObsOptions bind:connectionStatus={obsConnectionStatus} />
        </AccordionItem>

        <AccordionItem>
            {#snippet header()}
                <span class="flex">
                    Field Associations
                </span>
            {/snippet}
            <FieldAssociations />
        </AccordionItem>

        <AccordionItem>
            {#snippet header()}
                <span class="flex">
                    Display Mode Associations
                </span>
            {/snippet}
            <DisplayModeAssociations />
        </AccordionItem>
    </Accordion>
</main>
