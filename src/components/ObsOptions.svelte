<script lang="ts">
    import { Button, Checkbox, Input, Label, P } from 'flowbite-svelte';
    import { message } from '@tauri-apps/plugin-dialog';
    import OBSWebSocket from 'obs-websocket-js';
    import ConnectionStatus from '$lib/status';
    import PasswordInput from './PasswordInput.svelte';

    let {
        connectionStatus = $bindable(ConnectionStatus.Disconnected),
    }: { connectionStatus?: ConnectionStatus } = $props();

    let enabled = $state(false);
    let address = $state('127.0.0.1:4455');
    let password = $state('');

    let client = $state(new OBSWebSocket());

    const connect = async (event: Event) => {
        event.preventDefault();

        connectionStatus = ConnectionStatus.Connecting;

        const url =
            address.startsWith('ws://') || address.startsWith('wss://')
                ? address
                : `ws://${address}`;

        try {
            await client.connect(url, password);

            const version = await client.call('GetVersion');

            console.info(`OBS Version: ${version.obsVersion}`);
            console.info(` WebSocket: ${version.obsWebSocketVersion}`);
            console.info(` Platform: ${version.platformDescription}`);
            console.info(` RPC: ${version.rpcVersion}`);
        } catch (e: any) {
            await message('Error connecting to OBS!', {
                title: 'TM Switcher',
                kind: 'error',
            });
            console.error('Error connecting to OBS\n\n', e);
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        connectionStatus = ConnectionStatus.Connected;
    };

    const disconnect = async () => {
        await client.disconnect();
        connectionStatus = ConnectionStatus.Disconnected;
    };
</script>

<form onsubmit={connect} class="grid grid-cols-2 gap-4 pt-2">
    <div class="col-span-2">
        <Checkbox bind:checked={enabled}>Enable?</Checkbox>
    </div>

    {#if enabled}
        <div>
            <Label for="obsAddress" class="mb-2 block">Address</Label>
            <Input
                id="obsAddress"
                required
                placeholder="127.0.0.1:4455"
                bind:value={address}
            />
        </div>

        <div>
            <Label for="obsPassword" class="mb-2 block">Password</Label>
            <PasswordInput id="obsPassword" bind:value={password} />
        </div>

        {#if connectionStatus == ConnectionStatus.Connected}
            <Button class="col-span-2" color="blue" onclick={disconnect}>
                Disconnect
            </Button>
        {:else}
            <Button
                class="col-span-2"
                color="blue"
                type="submit"
                loading={connectionStatus == ConnectionStatus.Connecting}
            >
                Connect
            </Button>
        {/if}
    {/if}
</form>
