export type Rating = {
    id: number;
    user_id: number;
    movie_id: number;
    score: number;
    review: string | null;
    has_spoilers: boolean;
    created_at: string;
    updated_at: string;
};

export type RatingStats = {
    average: number | null;
    count: number;
};

export type RatingCard = {
    id: number;
    username: string;
    movie: {
        tmdb_id: number;
        title: string;
        release_year: number | null;
        poster_path: string | null;
    };
    score: number;
    review: string | null;
    has_spoilers: boolean;
    likes_count: number;
    liked: boolean;
    created_at: string;
};

export type Paginator<T> = {
    current_page: number;
    last_page: number;
    total: number;
    data: T[];
};
