<script lang="ts">
    import ConnectionStatus from '$lib/status';
    import { Spinner } from 'flowbite-svelte';
    import {
        CheckCircleSolid,
        CircleMinusSolid,
        CloseCircleSolid,
    } from 'flowbite-svelte-icons';

    let { connectionStatus }: { connectionStatus: ConnectionStatus } = $props();
</script>

<div class="pl-1">
    {#if connectionStatus == ConnectionStatus.Disconnected}
        <CircleMinusSolid />
    {:else if connectionStatus == ConnectionStatus.Connected}
        <CheckCircleSolid color="green" />
    {:else if connectionStatus == ConnectionStatus.Connecting}
        <Spinner size="5" />
    {:else if connectionStatus == ConnectionStatus.Failed}
        <CloseCircleSolid color="red" />
    {/if}
</div>
