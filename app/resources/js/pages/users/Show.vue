<script setup lang="ts">
import PageHeading from '@/components/PageHeading.vue';
import RatingList from '@/components/RatingList.vue';
import type { Paginator, RatingCard } from '@/lib/ratings';

const props = defineProps<{
  username: string;
  ratings: Paginator<RatingCard>;
}>();

const pageUrl = (page: number) => `/u/${props.username}?page=${page}`;
</script>

<template>
  <div class="mx-auto grid max-w-3xl gap-10 py-6">
    <PageHeading :title="username" :description="`${ratings.total} ${ratings.total === 1 ? 'rating' : 'ratings'}`" />
    <RatingList :ratings="ratings" :page-url="pageUrl" show-movie />
  </div>
</template>
