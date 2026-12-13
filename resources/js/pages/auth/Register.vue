<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import PageHeading from '@/components/PageHeading.vue';
import AuthFooter from '@/components/AuthFooter.vue';
import FormField from '@/components/FormField.vue';
import { Button } from '@/components/ui/button';
</script>

<template>
  <PageHeading title="Sign up" description="Your username is public and shown next to your ratings." />

  <Form
    action="/register"
    method="post"
    :reset-on-error="['password', 'password_confirmation']"
    class="grid gap-6"
    #default="{ errors, processing }"
  >
    <FormField name="username" label="Username" autocomplete="username" :error="errors.username" />
    <FormField name="email" label="Email" type="email" autocomplete="email" :error="errors.email" />
    <FormField name="password" label="Password" type="password" autocomplete="new-password" :error="errors.password" />
    <FormField
      name="password_confirmation"
      label="Confirm password"
      type="password"
      autocomplete="new-password"
      :error="errors.password_confirmation"
    />

    <Button type="submit" :disabled="processing">Create account</Button>
  </Form>

  <AuthFooter>
    <p>
      Already have an account?
      <Link href="/login" class="text-foreground underline-offset-4 hover:underline">Log in</Link>
    </p>
  </AuthFooter>
</template>
