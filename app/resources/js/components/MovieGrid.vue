<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import MoviePoster from '@/components/MoviePoster.vue';
import type { MovieSummary } from '@/lib/tmdb';

defineProps<{
  movies: MovieSummary[];
}>();
</script>

<template>
  <ul class="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3 md:grid-cols-5">
    <li v-for="movie in movies" :key="movie.id">
      <Link :href="`/movies/${movie.id}`" class="group grid gap-3">
        <MoviePoster :path="movie.poster_path" :title="movie.title" size="w342" />
        <div>
          <p class="leading-tight group-hover:underline">{{ movie.title }}</p>
          <p class="text-sm text-muted-foreground">{{ movie.release_date.slice(0, 4) || '—' }}</p>
        </div>
      </Link>
    </li>
  </ul>
</template>
