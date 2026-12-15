<script setup lang="ts">
import MovieSearch from '@/components/MovieSearch.vue';
</script>

<template>
  <section class="grid justify-items-center gap-6 border-b py-12 text-center md:py-16">
    <h1 class="font-heading text-5xl tracking-tight md:text-6xl">Every movie deserves a verdict.</h1>
    <p class="max-w-xl text-muted-foreground">
      Rate movies from 1 to 10, write reviews and see what other snobs think.
    </p>
    <MovieSearch large class="w-full max-w-xl" />
  </section>
</template>
