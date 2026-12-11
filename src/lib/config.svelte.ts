import { getContext, setContext } from 'svelte';
import { invoke } from '@tauri-apps/api/core';

export interface Association {
    obs: string;
}

export interface Attachments {
    fieldset: number;
    division: number;
}

export interface AudienceDisplayOptions {
    queueIntro: boolean;
    savedScore: boolean;
    flashRankings: boolean;
}

export interface RecordingOptions {
    recordIndividualMatches: boolean;
}

/** Plain serializable shape (what you load from / save to disk or the sidecar). */
export interface ConfigData {
    $schema?: string;
    attachments: Attachments;
    associations: Record<string, Association>;
    displayAssociations: Record<string, Association>;
    audienceDisplayOptions: AudienceDisplayOptions;
    recordingOptions: RecordingOptions;
}

export interface MatchTimeRecord {
    timestamp: string;
    recordingTime: string;
    streamTime: string;
    scheduledTime: string;
    match: string;
    team1?: string | null;
    team2?: string | null;
    team3?: string | null;
    team4?: string | null;
}

export class Config implements ConfigData {
    $schema = $state<string | undefined>(undefined);
    attachments = $state<Attachments>({ fieldset: -1, division: -1 });
    associations = $state<Record<string, Association>>({});
    displayAssociations = $state<Record<string, Association>>({});
    audienceDisplayOptions = $state<AudienceDisplayOptions>({
        queueIntro: true,
        savedScore: true,
        flashRankings: false,
    });
    recordingOptions = $state<RecordingOptions>({
        recordIndividualMatches: false,
    });

    constructor(data?: Partial<ConfigData>) {
        if (data) this.update(data);
    }

    /** Shallow-merge top-level sections; nested objects are replaced as given. */
    update(patch: Partial<ConfigData>) {
        const p = structuredClone(
            $state.snapshot(patch)
        ) as Partial<ConfigData>;
        if (p.$schema !== undefined) this.$schema = p.$schema;
        if (p.attachments) this.attachments = p.attachments;
        if (p.associations) this.associations = p.associations;
        if (p.displayAssociations)
            this.displayAssociations = p.displayAssociations;
        if (p.audienceDisplayOptions)
            this.audienceDisplayOptions = p.audienceDisplayOptions;
        if (p.recordingOptions) this.recordingOptions = p.recordingOptions;
    }

    setAssociation(name: string, obs: string) {
        this.associations[name] = { obs };
    }

    removeAssociation(name: string) {
        delete this.associations[name];
    }

    setDisplayAssociation(name: string, obs: string) {
        this.displayAssociations[name] = { obs };
    }

    removeDisplayAssociation(name: string) {
        delete this.displayAssociations[name];
    }

    /** Plain, non-proxied copy for saving or sending over IPC. */
    toJSON(): ConfigData {
        return $state.snapshot({
            ...(this.$schema !== undefined && { $schema: this.$schema }),
            attachments: this.attachments,
            associations: this.associations,
            displayAssociations: this.displayAssociations,
            audienceDisplayOptions: this.audienceDisplayOptions,
            recordingOptions: this.recordingOptions,
        }) as ConfigData;
    }
}

const KEY = Symbol('config');
export const setConfig = (c: Config) => setContext(KEY, c);
export const getConfig = () => getContext<Config>(KEY);

export const readConfig = async () => {
    const config_file_name = await invoke<string>('get_config_file');

    return await invoke<Config>('read_config_from_file', {
        path: config_file_name,
    });
};

export const writeConfig = async (config: Config) => {
    const config_file_name = await invoke<string>('get_config_file');

    await invoke('write_config_to_file', {
        path: config_file_name,
        config,
    });
};
