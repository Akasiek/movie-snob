<script setup lang="ts">
import { StarIcon } from '@lucide/vue';
import { computed } from 'vue';
import MovieSection from '@/components/MovieSection.vue';
import RatingList from '@/components/RatingList.vue';
import type { Paginator, RatingCard, RatingStats } from '@/lib/ratings';

const props = defineProps<{
  tmdbId: number;
  stats: RatingStats;
  ratings: Paginator<RatingCard>;
}>();

const pageUrl = (page: number) => `/movies/${props.tmdbId}?page=${page}`;
// Computed because saving a rating re-renders this page with new props.
const countLabel = computed(() => `${props.stats.count} ${props.stats.count === 1 ? 'rating' : 'ratings'}`);
</script>

<template>
  <MovieSection title="Ratings">
    <p v-if="stats.average !== null" class="flex items-center gap-2">
      <StarIcon class="size-5 fill-foreground" aria-hidden="true" />
      <span class="text-2xl font-semibold">{{ stats.average.toFixed(1) }}</span>
      <span class="text-muted-foreground">/ 10 · {{ countLabel }}</span>
    </p>

    <RatingList :ratings="ratings" :page-url="pageUrl" show-user class="mt-4" />
  </MovieSection>
</template>
