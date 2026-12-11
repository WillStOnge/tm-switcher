<script lang="ts">
    import VexTmOptions from '../components/VexTmOptions.svelte';
    import ObsOptions from '../components/ObsOptions.svelte';
    import { Accordion, AccordionItem } from 'flowbite-svelte';
    import ConnectionStatus from '$lib/status';
    import ConnectionStatusIcon from '../components/ConnectionStatusIcon.svelte';

    let tmConnectionStatus = $state(ConnectionStatus.Disconnected);
    let obsConnectionStatus = $state(ConnectionStatus.Disconnected);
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
    </Accordion>
</main>
