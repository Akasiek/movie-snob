<script setup lang="ts">
import MovieCast from '@/components/MovieCast.vue';
import MovieSection from '@/components/MovieSection.vue';
import type { Movie } from '@/lib/tmdb';

defineProps<{
  movie: Movie;
}>();
</script>

<template>
  <div class="grid content-start gap-8">
    <MovieSection v-if="movie.directors.length" title="Directed by">
      <p>{{ movie.directors.join(', ') }}</p>
    </MovieSection>

    <MovieCast v-if="movie.cast.length" :cast="movie.cast" />
  </div>
</template>
