<script setup lang="ts">
defineProps<{
  error: {
    status: number;
    message: string;
  };
}>();

const customMsg: Record<number, string> = {
  404: 'Are you lost, little one?',
  403: "You shouldn't be here!",
};
</script>

<template>
  <div class="flex flex-col items-center gap-5 py-24 text-center">
    <h1 class="font-heading text-5xl tracking-tight">
      {{ customMsg[error.status] ?? error.message }}
    </h1>

    <hr class="w-24" />

    <p class="text-muted-foreground">
      {{ error.status }}
    </p>
  </div>
</template>
