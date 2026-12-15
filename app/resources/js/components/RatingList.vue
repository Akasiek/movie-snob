<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import LikeButton from '@/components/LikeButton.vue';
import MoviePoster from '@/components/MoviePoster.vue';
import Pagination from '@/components/Pagination.vue';
import ReviewText from '@/components/ReviewText.vue';
import SpoilerReview from '@/components/SpoilerReview.vue';
import StarScore from '@/components/StarScore.vue';
import { formatDate, type Paginator, type RatingCard } from '@/lib/ratings';

defineProps<{
  ratings: Paginator<RatingCard>;
  pageUrl: (page: number) => string;
  showMovie?: boolean;
  showUser?: boolean;
}>();
</script>

<template>
  <div class="grid gap-6">
    <ul v-if="ratings.data.length" class="grid gap-6">
      <li v-for="rating in ratings.data" :key="rating.id" class="flex gap-4">
        <Link v-if="showMovie" :href="`/movies/${rating.movie.tmdb_id}`" class="w-16 shrink-0">
          <MoviePoster :path="rating.movie.poster_path" :title="rating.movie.title" size="w154" />
        </Link>

        <div class="grid content-start gap-2">
          <Link v-if="showMovie" :href="`/movies/${rating.movie.tmdb_id}`" class="font-medium hover:underline">
            {{ rating.movie.title }}
            <span v-if="rating.movie.release_year" class="text-muted-foreground"
              >({{ rating.movie.release_year }})</span
            >
          </Link>
          <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
            <Link v-if="showUser" :href="`/u/${rating.username}`" class="font-medium hover:underline">
              {{ rating.username }}
            </Link>
            <StarScore :score="rating.score" />
            <time :datetime="rating.created_at" class="text-muted-foreground">{{ formatDate(rating.created_at) }}</time>
          </div>
          <SpoilerReview v-if="rating.review && rating.has_spoilers" :review="rating.review" />
          <ReviewText v-else-if="rating.review" :review="rating.review" />
          <div v-if="rating.review" class="flex items-center gap-4">
            <LikeButton :rating-id="rating.id" :count="rating.likes_count" :liked="rating.liked" />
            <Link :href="`/ratings/${rating.id}`" class="text-sm text-muted-foreground hover:text-foreground">
              {{ rating.comments_count }} {{ rating.comments_count === 1 ? 'comment' : 'comments' }}
            </Link>
          </div>
        </div>
      </li>
    </ul>
    <p v-else class="text-muted-foreground">No ratings yet.</p>

    <Pagination :page="ratings.current_page" :total-pages="ratings.last_page" :page-url="pageUrl" />
  </div>
</template>
