<script lang="ts">
    import { Button, Checkbox, Input, Label } from 'flowbite-svelte';
    import { message } from '@tauri-apps/plugin-dialog';
    import OBSWebSocket from 'obs-websocket-js';
    import ConnectionStatus from '$lib/status';

    let enabled = $state(false);
    let address = $state('127.0.0.1:4455');
    let password = $state('');
    let connectionStatus = $state(ConnectionStatus.None);

    const connectToObs = async (event: Event) => {
        event.preventDefault();

        connectionStatus = ConnectionStatus.Connecting;

        const client = new OBSWebSocket();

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
</script>

<h3 class="font-bold pt-4">OBS Connection</h3>
<hr />
<form onsubmit={connectToObs} class="grid grid-cols-2 gap-4 pt-2">
    <div class="col-span-2">
        <Checkbox bind:checked={enabled}>Enable?</Checkbox>
    </div>

    {#if enabled}
        <div>
            <Label for="obsAddress" class="mb-2 block">Address</Label>
            <Input
                id="obsAddress"
                name="vexTmAddress"
                required
                placeholder="127.0.0.1:4455"
                bind:value={address}
            />
        </div>

        <div>
            <Label for="obsPassword" class="mb-2 block">Password</Label>
            <Input id="obsPassword" name="obsPassword" bind:value={password} />
        </div>

        <Button class="col-span-2" color="blue" type="submit">Connect</Button>
    {/if}
</form>
