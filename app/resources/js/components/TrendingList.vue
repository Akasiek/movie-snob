<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import MoviePoster from '@/components/MoviePoster.vue';
import type { MovieSummary } from '@/lib/tmdb';

defineProps<{
  movies: MovieSummary[];
}>();
</script>

<template>
  <!-- A scrolling row on phones, a ranked list beside the feed on wider screens. -->
  <ol class="-mx-4 flex gap-4 overflow-x-auto px-4 pb-2 md:mx-0 md:grid md:gap-3 md:overflow-visible md:px-0 md:pb-0">
    <li v-for="(movie, index) in movies" :key="movie.id" class="w-28 shrink-0 md:w-auto">
      <Link
        :href="`/movies/${movie.id}`"
        class="group grid gap-2 md:grid-cols-[1.5rem_2.5rem_1fr] md:items-center md:gap-3"
      >
        <span class="hidden font-heading text-2xl text-muted-foreground md:block">{{ index + 1 }}</span>
        <MoviePoster :path="movie.poster_path" :title="movie.title" size="w154" />
        <div>
          <p class="text-sm leading-tight group-hover:underline">{{ movie.title }}</p>
          <p class="text-xs text-muted-foreground">{{ movie.release_date.slice(0, 4) || '—' }}</p>
        </div>
      </Link>
    </li>
  </ol>
</template>
