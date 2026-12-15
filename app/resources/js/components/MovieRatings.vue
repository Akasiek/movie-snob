<script setup lang="ts">
import MovieSection from '@/components/MovieSection.vue';
import RatingList from '@/components/RatingList.vue';
import type { Paginator, RatingCard } from '@/lib/ratings';

const props = defineProps<{
  tmdbId: number;
  ratings: Paginator<RatingCard>;
}>();

const pageUrl = (page: number) => `/movies/${props.tmdbId}?page=${page}`;
</script>

<template>
  <MovieSection title="Ratings">
    <RatingList :ratings="ratings" :page-url="pageUrl" show-user />
  </MovieSection>
</template>
