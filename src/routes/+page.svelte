<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { message } from '@tauri-apps/plugin-dialog';
  import { Button, ButtonGroup, Checkbox, Label, Input, InputAddon } from "flowbite-svelte";
  import { warn, debug, trace, info, error } from '@tauri-apps/plugin-log';

  let vexTmAddress = $state("127.0.0.1:80");
  let vexTmApiKey = $state("testtesttest");
  let connectedToVexTm = $state(false);
  let connectingToVexTm = $state(false);

  const connectToVexTm = async (event: Event) => {
    event.preventDefault();

    connectedToVexTm = false;
    connectingToVexTm = true;

    let errorCode: number;

    try {
      errorCode = await invoke("connect_to_vex_tm", { address: vexTmAddress, api_key: vexTmApiKey });
    } catch (e) {
      await message("Failed to call Tauri runtime!", { title: 'TM Switcher', kind: 'error' });
      return;
    }
    finally {
        connectingToVexTm = false;
    }

    if (errorCode) {
        await message(`Failed to connect to VEX TM\nError code: ${errorCode}`, { title: 'TM Switcher', kind: 'error' });
        return;
    }

    await message("Connected to TM", { title: 'TM Switcher', kind: 'success' });
    connectedToVexTm = true;
  }

    let obsEnabled = $state(false);
    let obsAddress = $state("127.0.0.1:4455");
    let obsPassword = $state("");
    let connectedToObs = $state(false);
    let connectingToObs = $state(false);

    const connectToObs = async (event: Event) => {
        event.preventDefault();
    }
</script>

<main class="p-4 pt-2">
    <h3 class="font-bold">VEX TM Connection</h3>
    <hr>
    <form onsubmit={connectToVexTm} class="grid grid-cols-2 gap-4 pt-2">
        <div>
            <Label for="vexTmAddress" class="mb-2 block">Address</Label>
            <Input id="vexTmAddress" name="vexTmAddress" required placeholder="127.0.0.1:80" bind:value={vexTmAddress} />
        </div>

        <div>
            <Label for="vexTmApiKey" class="mb-2 block">API Key</Label>
            <Input id="vexTmApiKey" name="vexTmApiKey" required bind:value={vexTmApiKey} />
        </div>

        <Button class="col-span-2" color="blue" type="submit" disabled={connectingToVexTm}>Connect</Button>
    </form>

    <h3 class="font-bold pt-4">OBS Connection</h3>
    <hr>
    <form onsubmit={connectToObs} class="grid grid-cols-2 gap-4 pt-2">
        <div class="col-span-2">
            <Checkbox bind:checked={obsEnabled}>Enable?</Checkbox>
        </div>

        {#if obsEnabled}
            <div>
                <Label for="obsAddress" class="mb-2 block">Address</Label>
                <Input id="obsAddress" name="vexTmAddress" required placeholder="127.0.0.1:4455" bind:value={obsAddress} />
            </div>

            <div>
                <Label for="obsPassword"  class="mb-2 block">Password</Label>
                <Input id="obsPassword" name="obsPassword" required bind:value={obsPassword} />
            </div>

            <Button class="col-span-2" color="blue" type="submit" disabled={connectingToObs}>Connect</Button>
        {/if}
    </form>
</main>

