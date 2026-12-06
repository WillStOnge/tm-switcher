<script lang="ts">
    import { Client, type ConnectionResult } from '@willstonge/vex-tm-client';
    import { message } from '@tauri-apps/plugin-dialog';
    import { Button, Input, Label } from 'flowbite-svelte';
    import { invoke } from '@tauri-apps/api/core';
    import ConnectionStatus from '$lib/status';
    import { fetch as tauriFetch } from "@tauri-apps/plugin-http";

    let address = $state('127.0.0.1:8080');
    let apiKey = $state('testtesttest');
    let connectionStatus = $state(ConnectionStatus.None);

    interface TmAuthOptions {
        clientId: string;
        clientSecret: string;
        expirationDate: string;
    }
	

const tauriSocketFactory: SocketFactory = async (url, headers) => {
  const ws = await TauriWebSocket.connect(url, { headers });
  return {
    send: (d) => ws.send(d),
    close: () => void ws.disconnect(),
    onMessage: (cb) => void ws.addListener((m) => {
      if (m.type === "Text" && typeof m.data === "string") cb(m.data);
    }),
    onClose: (cb) => void ws.addListener((m) => { if (m.type === "Close") cb(); }),
  };
};

    const connect = async (event: Event) => {
        event.preventDefault();

        connectionStatus = ConnectionStatus.Connecting;

        let tmAuthOptions: TmAuthOptions;

        try {
            tmAuthOptions = await invoke<TmAuthOptions>(
                'fetch_tm_auth_options'
            );
        } catch (e) {
            await message('Failed to call Tauri runtime', {
                title: 'TM Switcher',
                kind: 'error',
            });
            console.error('Failed to call Tauri runtime\n\n', e);
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

	const url =
            address.startsWith('http://') || address.startsWith('https://')
                ? address
                : `http://${address}`;


        const client = new Client({
	    address: url,
            clientAPIKey: apiKey,
            authorization: {
                client_id: tmAuthOptions.clientId,
                client_secret: tmAuthOptions.clientSecret,
                grant_type: 'client_credentials',
                expiration_date: Number.parseInt(tmAuthOptions.expirationDate),
            },
	    fetch: tauriFetch,
	    socketFactory: tauriSocketFactory,
        });

        let result: ConnectionResult;

        try {
            result = await client.connect();
        } catch (e) {
            await message('Error connecting to VEX TM!', {
                title: 'TM Switcher',
                kind: 'error',
            });
            console.error(`Error connecting to VEX TM\n\n${e}`);
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        if (!result.success) {
            console.error(
                `Failed to connect to VEX TM (${result.error})\n\n${JSON.stringify(result.error_details)}`
            );
            return;
        }

        await message('Connected to TM', {
            title: 'TM Switcher',
            kind: 'info',
        });

        connectionStatus = ConnectionStatus.Connected;
    };
</script>

<h3 class="font-bold">VEX TM Connection</h3>
<hr />
<form onsubmit={connect} class="grid grid-cols-2 gap-4 pt-2">
    <div>
        <Label for="vexTmAddress" class="mb-2 block">Address</Label>
        <Input
            id="vexTmAddress"
            name="vexTmAddress"
            required
            placeholder="127.0.0.1:80"
            bind:value={address}
        />
    </div>

    <div>
        <Label for="vexTmApiKey" class="mb-2 block">API Key</Label>
        <Input
            id="vexTmApiKey"
            name="vexTmApiKey"
            required
            bind:value={apiKey}
        />
    </div>

    <Button
        class="col-span-2"
        color="blue"
        type="submit"
    >
        Connect
    </Button>
</form>
