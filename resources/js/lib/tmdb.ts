// Sizes TMDB serves for posters: https://developer.themoviedb.org/docs/image-basics
export type PosterSize = 'w92' | 'w154' | 'w185' | 'w342' | 'w500' | 'w780' | 'original';

export function posterUrl(path: string | null, size: PosterSize = 'w342'): string | null {
    return path ? `https://image.tmdb.org/t/p/${size}${path}` : null;
}
