<script setup lang="ts">
import MovieCast from '@/components/MovieCast.vue';
import MovieSection from '@/components/MovieSection.vue';
import PageHeading from '@/components/PageHeading.vue';
import type { Movie } from '@/lib/tmdb';

const props = defineProps<{
  movie: Movie;
}>();

const facts = [
  props.movie.release_year,
  props.movie.runtime ? `${props.movie.runtime} min` : null,
  props.movie.genres.join(', '),
].filter(Boolean);
</script>

<template>
  <div class="grid content-start gap-8">
    <PageHeading :title="movie.title" :description="movie.tagline" />

    <p v-if="facts.length" class="text-sm text-muted-foreground">{{ facts.join(' · ') }}</p>
    <p v-if="movie.original_title !== movie.title" class="text-sm text-muted-foreground">
      Original title: {{ movie.original_title }}
    </p>

    <p v-if="movie.overview" class="leading-relaxed">{{ movie.overview }}</p>

    <MovieSection v-if="movie.directors.length" title="Directed by">
      <p>{{ movie.directors.join(', ') }}</p>
    </MovieSection>

    <MovieCast v-if="movie.cast.length" :cast="movie.cast" />
  </div>
</template>
