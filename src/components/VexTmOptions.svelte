<script lang="ts">
    import {
        Client,
        Division,
        Fieldset,
        type ConnectionResult,
        type SocketFactory,
    } from '@willstonge/vex-tm-client';
    import { message } from '@tauri-apps/plugin-dialog';
    import { Button, Input, Label, Select } from 'flowbite-svelte';
    import { invoke } from '@tauri-apps/api/core';
    import ConnectionStatus from '$lib/status';
    import { fetch as tauriFetch } from '@tauri-apps/plugin-http';
    import WebSocket from '@tauri-apps/plugin-websocket';
    import PasswordInput from './PasswordInput.svelte';
    import { getConfig } from '$lib/config.svelte';

    let {
        connectionStatus = $bindable(ConnectionStatus.Disconnected),
    }: { connectionStatus?: ConnectionStatus } = $props();

    const config = getConfig();

    let address = $state('127.0.0.1:8080');
    let apiKey = $state('testtesttest');

    let fieldsets = $state<Fieldset[]>([]);
    let divisions = $state<Division[]>([]);

    let client = $state<Client>();

    interface TmAuthOptions {
        clientId: string;
        clientSecret: string;
        expirationDate: string;
    }

    const tauriSocketFactory: SocketFactory = async (
        url: string,
        headers: Record<string, string>
    ) => {
        const ws = await WebSocket.connect(url, { headers });
        return {
            send: (data: string) => ws.send(data),
            close: () => void ws.disconnect(),
            onMessage: (cb: (text: string) => void) =>
                void ws.addListener((m) => {
                    if (m.type === 'Text' && typeof m.data === 'string')
                        cb(m.data);
                }),
            onClose: (cb: () => void) =>
                void ws.addListener((m) => {
                    if (m.type === 'Close') cb();
                }),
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

        client = new Client({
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
            console.error(`Error connecting to VEX TM\n\n${e}`);
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        if (!result.success) {
            console.error(
                `Failed to connect to VEX TM (${result.error})\n\n${JSON.stringify(result.error_details)}`
            );
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        const eventInfo = await client.getEventInfo();

        if (!eventInfo.success) {
            console.error(
                `Failed to read event info (${eventInfo.error})\n\n${JSON.stringify(eventInfo.error_details)}`
            );
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        console.info(`Event Code: ${eventInfo.data.code}`);
        console.info(`Event Name: ${eventInfo.data.name}`);

        const fieldsetsResult = await client.getFieldsets();

        if (!fieldsetsResult.success) {
            console.error(
                `Failed to read fieldsets (${fieldsetsResult.error})\n\n${JSON.stringify(fieldsetsResult.error_details)}`
            );
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        fieldsets = fieldsetsResult.data;

        const divisionsResult = await client.getDivisions();

        if (!divisionsResult.success) {
            console.error(
                `Failed to read divisions (${divisionsResult.error})\n\n${JSON.stringify(divisionsResult.error_details)}`
            );
            connectionStatus = ConnectionStatus.Failed;
            return;
        }

        divisions = divisionsResult.data;

        connectionStatus = ConnectionStatus.Connected;
    };
</script>

<form onsubmit={connect} class="grid grid-cols-2 gap-4 pt-2">
    <div>
        <Label for="vexTmAddress" class="mb-2 block">Address</Label>
        <Input
            id="vexTmAddress"
            required
            placeholder="127.0.0.1:80"
            bind:value={address}
        />
    </div>

    <div>
        <Label for="vexTmApiKey" class="mb-2 block">API Key</Label>
        <PasswordInput id="vexTmApiKey" bind:value={apiKey} />
    </div>

    <Button
        class="col-span-2"
        color="blue"
        type="submit"
        loading={connectionStatus == ConnectionStatus.Connecting}
    >
        Connect
    </Button>

    {#if connectionStatus == ConnectionStatus.Connected}
        <div>
            <Label for="fieldsetId" class="mb-2 block">Fieldset</Label>
            <Select
                id="fieldsetId"
                items={fieldsets.map((fs) => {
                    return { value: fs.id, name: fs.name };
                })}
                bind:value={config.attachments.fieldset}
            />
        </div>

        <div>
            <Label for="divisionId" class="mb-2 block">Division</Label>
            <Select
                id="divisionId"
                items={divisions.map((d) => {
                    return { value: d.id, name: d.name };
                })}
                bind:value={config.attachments.division}
            />
        </div>
    {/if}
</form>
