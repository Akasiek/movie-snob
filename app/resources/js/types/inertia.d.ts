// Props shared on every page by src/http/middleware/handle_inertia_requests.rs.
declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: { user: { username: string; is_admin: boolean } | null };
        };
        flashDataType: {
            toast?: string;
        };
    }
}

export {};
