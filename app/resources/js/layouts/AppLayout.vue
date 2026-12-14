<script setup lang="ts">
import Footer from '@/components/Footer.vue';
import Header from '@/components/Header.vue';
import StatusMessage from '@/components/StatusMessage.vue';
</script>

<template>
  <div class="flex min-h-screen flex-col">
    <Header />

    <main class="mx-auto w-full max-w-5xl flex-1 px-4 py-8">
      <StatusMessage />
      <slot />
    </main>

    <Footer />
  </div>
</template>
