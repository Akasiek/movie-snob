<script setup lang="ts">
import MovieBackdrop from '@/components/MovieBackdrop.vue';
import MovieDetails from '@/components/MovieDetails.vue';
import MoviePoster from '@/components/MoviePoster.vue';
import type { Movie } from '@/lib/tmdb';

defineProps<{
  movie: Movie;
}>();
</script>

<template>
  <MovieBackdrop v-if="movie.backdrop_path" :path="movie.backdrop_path" />

  <article class="grid gap-10 py-6 md:grid-cols-[28rem_auto] md:gap-12">
    <MoviePoster :path="movie.poster_path" :title="movie.title" size="original" />
    <MovieDetails :movie="movie" />
  </article>
</template>
