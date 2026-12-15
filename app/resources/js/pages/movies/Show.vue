<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import MovieBackdrop from '@/components/MovieBackdrop.vue';
import MovieDetails from '@/components/MovieDetails.vue';
import MovieHero from '@/components/MovieHero.vue';
import MovieRatings from '@/components/MovieRatings.vue';
import MovieSection from '@/components/MovieSection.vue';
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

  <article class="grid gap-12 py-6">
    <MovieHero :movie="movie" :stats="stats">
      <!-- Keyed so creating or deleting a rating resets the form state. -->
      <RatingForm
        v-if="page.props.auth.user"
        :key="my_rating?.id ?? 'new'"
        :tmdb-id="movie.tmdb_id"
        :rating="my_rating"
      />
      <p v-else class="text-sm text-muted-foreground">
        <Link href="/login" class="text-foreground underline-offset-4 hover:underline">Log in</Link> to rate this movie.
      </p>
    </MovieHero>

    <div class="grid gap-12 md:grid-cols-[minmax(0,1fr)_16rem]">
      <div class="grid content-start gap-8">
        <MovieSection v-if="movie.overview" title="Overview">
          <p class="leading-relaxed">{{ movie.overview }}</p>
        </MovieSection>
        <MovieRatings :tmdb-id="movie.tmdb_id" :ratings="ratings" />
      </div>
      <MovieDetails :movie="movie" />
    </div>
  </article>
</template>
