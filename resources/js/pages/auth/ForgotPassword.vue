<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import PageHeading from '@/components/PageHeading.vue';
import AuthFooter from '@/components/AuthFooter.vue';
import FormField from '@/components/FormField.vue';
import { Button } from '@/components/ui/button';
</script>

<template>
  <PageHeading title="Forgot password" description="We'll email you a link to set a new one." />

  <Form action="/forgot-password" method="post" class="grid gap-6" #default="{ errors, processing }">
    <FormField name="email" label="Email" type="email" autocomplete="email" :error="errors.email" />

    <Button type="submit" :disabled="processing">Send reset link</Button>
  </Form>

  <AuthFooter>
    <Link href="/login" class="text-foreground underline-offset-4 hover:underline">Back to log in</Link>
  </AuthFooter>
</template>
