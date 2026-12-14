<script setup lang="ts">
import tmdbLogo from '@/../images/tmdb.svg';
</script>

<template>
  <footer class="border-t">
    <div class="mx-auto flex max-w-5xl items-center gap-4 px-4 py-6 text-sm text-muted-foreground">
      <a href="https://www.themoviedb.org" class="shrink-0">
        <img :src="tmdbLogo" alt="The Movie Database (TMDB)" class="h-3" />
      </a>
      <p>This product uses the TMDB API but is not endorsed or certified by TMDB.</p>
    </div>
  </footer>
</template>
