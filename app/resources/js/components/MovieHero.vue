<script setup lang="ts">
import { StarIcon } from '@lucide/vue';
import { computed } from 'vue';
import MoviePoster from '@/components/MoviePoster.vue';
import PageHeading from '@/components/PageHeading.vue';
import type { RatingStats } from '@/lib/ratings';
import type { Movie } from '@/lib/tmdb';

const props = defineProps<{
  movie: Movie;
  stats: RatingStats;
}>();

const facts = [
  props.movie.release_year,
  props.movie.runtime ? `${props.movie.runtime} min` : null,
  props.movie.genres.join(', '),
].filter(Boolean);

// Computed because saving a rating re-renders this page with new props.
const countLabel = computed(() => `${props.stats.count} ${props.stats.count === 1 ? 'rating' : 'ratings'}`);
</script>

<template>
  <section class="grid gap-6 sm:grid-cols-[12rem_auto] md:grid-cols-[16rem_auto] md:gap-10">
    <div class="w-40 sm:w-auto">
      <MoviePoster :path="movie.poster_path" :title="movie.title" size="w500" />
    </div>

    <div class="grid content-start gap-4">
      <PageHeading :title="movie.title" :description="movie.tagline" />

      <p v-if="facts.length" class="text-sm text-muted-foreground">{{ facts.join(' · ') }}</p>
      <p v-if="movie.original_title !== movie.title" class="text-sm text-muted-foreground">
        Original title: {{ movie.original_title }}
      </p>

      <p v-if="stats.average !== null" class="flex items-center gap-2">
        <StarIcon class="size-5 fill-foreground" aria-hidden="true" />
        <span class="text-2xl font-semibold">{{ stats.average.toFixed(1) }}</span>
        <span class="text-muted-foreground">/ 10 · {{ countLabel }}</span>
      </p>

      <slot />
    </div>
  </section>
</template>
