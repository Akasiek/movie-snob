<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import MovieBackdrop from '@/components/MovieBackdrop.vue';
import MovieDetails from '@/components/MovieDetails.vue';
import MoviePoster from '@/components/MoviePoster.vue';
import MovieRatings from '@/components/MovieRatings.vue';
import RatingForm from '@/components/RatingForm.vue';
import type { Paginator, Rating, RatingCard, RatingStats } from '@/lib/ratings';
import type { Movie } from '@/lib/tmdb';

defineProps<{
  movie: Movie;
  my_rating: Rating | null;
  stats: RatingStats;
  ratings: Paginator<RatingCard>;
}>();

const page = usePage();
</script>

<template>
  <MovieBackdrop v-if="movie.backdrop_path" :path="movie.backdrop_path" />

  <article class="grid gap-10 py-6 md:grid-cols-[28rem_auto] md:gap-12">
    <MoviePoster :path="movie.poster_path" :title="movie.title" size="original" />
    <div class="grid content-start gap-8">
      <MovieDetails :movie="movie" />
      <RatingForm v-if="page.props.auth.user" :tmdb-id="movie.tmdb_id" :rating="my_rating" />
      <MovieRatings :tmdb-id="movie.tmdb_id" :stats="stats" :ratings="ratings" />
    </div>
  </article>
</template>
