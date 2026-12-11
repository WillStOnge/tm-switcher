<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { openPath } from '@tauri-apps/plugin-opener';
    import {
        DarkMode,
        Navbar,
        NavBrand,
        NavLi,
        NavUl,
        NavHamburger,
    } from 'flowbite-svelte';
    import { version } from '../../package.json';
    import { warn, debug, trace, info, error } from '@tauri-apps/plugin-log';
    import '../app.css';
    import { message } from '@tauri-apps/plugin-dialog';
    import { Config, setConfig } from '$lib/config.svelte';

    const config = new Config();
    setConfig(config);

    let { children } = $props();

    // TODO Remake this with its own set of functions. This is JANK
    const forwardConsole = (
        fnName: 'log' | 'debug' | 'info' | 'warn' | 'error',
        logger: (message: string) => Promise<void>
    ) => {
        const original = console[fnName];
        console[fnName] = (message) => {
            original(message);
            logger(message);
        };
    };

    $effect(() => {
        forwardConsole('log', trace);
        forwardConsole('debug', debug);
        forwardConsole('info', info);
        forwardConsole('warn', warn);
        forwardConsole('error', error);
    });

    const openLogFile = async (event: Event) => {
        let logFile: string;

        try {
            logFile = await invoke('get_log_file');
        } catch (e) {
            console.error(e);
            await message('Failed to call Tauri runtime', {
                title: 'TM Switcher',
                kind: 'error',
            });
            return;
        }

        await openPath(logFile);
    };

    const openMatchTimes = async (event: Event) => {
        let matchTimes: string;

        try {
            matchTimes = await invoke('get_match_times_file');
        } catch (e) {
            console.error(e);
            await message('Failed to call Tauri runtime', {
                title: 'TM Switcher',
                kind: 'error',
            });
            return;
        }

        await openPath(matchTimes);
    };

    const openConfigFile = async (event: Event) => {
        let configFile: string;

        try {
            configFile = await invoke('get_config_file');
        } catch (e) {
            console.error(e);
            await message('Failed to call Tauri runtime', {
                title: 'TM Switcher',
                kind: 'error',
            });
            return;
        }

        await openPath(configFile);
    };
</script>

<header
    class="sticky start-0 top-0 z-20 p-4 border-b border-gray-200 bg-white dark:border-gray-600 dark:bg-gray-800"
>
    <Navbar>
        <NavBrand>
            <span
                class="self-center text-2xl font-semibold whitespace-nowrap dark:text-white"
            >
                TM Switcher v{version}
            </span>
        </NavBrand>
        <div class="flex md:order-2">
            <DarkMode class="dark:text-white!" />
            <NavHamburger />
        </div>
        <NavUl class="order-1">
            <NavLi onclick={openLogFile} class="dark:text-white!">
                Log File
            </NavLi>
            <NavLi onclick={openMatchTimes} class="dark:text-white!">
                Match Times
            </NavLi>
            <NavLi onclick={openConfigFile} class="dark:text-white!">
                Config File
            </NavLi>
        </NavUl>
    </Navbar>
</header>

{@render children()}
