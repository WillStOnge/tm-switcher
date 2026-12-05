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

export interface Config {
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
