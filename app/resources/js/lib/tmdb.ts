// Sizes TMDB serves for posters: https://developer.themoviedb.org/docs/image-basics
export type PosterSize = 'w92' | 'w154' | 'w185' | 'w342' | 'w500' | 'w780' | 'original';

export function posterUrl(path: string | null, size: PosterSize = 'w342'): string | null {
    return path ? `https://image.tmdb.org/t/p/${size}${path}` : null;
}

export type BackdropSize = 'w300' | 'w780' | 'w1280' | 'original';

export function backdropUrl(path: string | null, size: BackdropSize = 'w1280'): string | null {
    return path ? `https://image.tmdb.org/t/p/${size}${path}` : null;
}

export type MovieSummary = {
    id: number;
    title: string;
    original_title: string;
    release_date: string;
    poster_path: string | null;
    overview: string;
};

export type SearchResults = {
    page: number;
    total_pages: number;
    total_results: number;
    results: MovieSummary[];
};

export type CastMember = {
    id: number;
    name: string;
    character: string;
    profile_path: string | null;
};

export type Movie = {
    tmdb_id: number;
    title: string;
    original_title: string;
    release_year: number | null;
    poster_path: string | null;
    backdrop_path: string | null;
    overview: string;
    tagline: string;
    runtime: number | null;
    genres: string[];
    directors: string[];
    cast: CastMember[];
};
