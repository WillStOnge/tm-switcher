<script lang="ts">
    import { Button, Input } from 'flowbite-svelte';
    import { EyeOutline, EyeSlashOutline } from 'flowbite-svelte-icons';

    let { value = $bindable(''), id = '' }: { value?: string; id?: string } =
        $props();

    let passwordVisible = $state(false);

    const togglePasswordVisible = () => {
        passwordVisible = !passwordVisible;
    };
</script>

<Input {id} type={passwordVisible ? 'text' : 'password'} bind:value>
    {#snippet right()}
        <Button onclick={togglePasswordVisible} class="p-1!">
            {#if passwordVisible}
                <EyeSlashOutline class="text-primary-700 h-6 w-6" />
            {:else}
                <EyeOutline class="text-primary-700 h-6 w-6" />
            {/if}
        </Button>
    {/snippet}
</Input>
