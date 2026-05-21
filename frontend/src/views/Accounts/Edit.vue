<template>
  <div style="max-width:760px;">
    <div style="display:flex; align-items:center; gap:1rem; margin-bottom:1.5rem;">
      <RouterLink :to="`/accounts/${id}`" class="btn btn-outline btn-sm">← Volver</RouterLink>
      <h1>Editar cuenta</h1>
    </div>

    <div v-if="error"   class="alert alert-error">{{ error }}</div>
    <div v-if="loading" style="text-align:center; padding:3rem; color:var(--text-muted);">Cargando...</div>

    <div v-else class="card">
      <form @submit.prevent="save">
        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem;">
          <div class="form-group" style="grid-column:1/-1;">
            <label>Concepto *</label>
            <textarea v-model="form.concept" required rows="3"></textarea>
          </div>
          <div class="form-group">
            <label>Valor (COP) *</label>
            <input type="number" v-model.number="form.amount" required min="1" />
          </div>
          <div class="form-group">
            <label>Fecha de emisión</label>
            <input type="date" v-model="form.issue_date" />
          </div>
          <div class="form-group">
            <label>Forma de pago</label>
            <select v-model="form.payment_method_id">
              <option value="">— Sin cambiar —</option>
              <option v-for="m in methods" :key="m.id" :value="m.id">{{ m.name }}</option>
            </select>
          </div>
          <div class="form-group">
            <label>Notas internas</label>
            <textarea v-model="form.notes" rows="2"></textarea>
          </div>
        </div>
        <div style="display:flex; gap:.75rem; margin-top:.5rem;">
          <button type="submit" class="btn btn-primary" :disabled="saving">
            {{ saving ? 'Guardando...' : '💾 Guardar cambios' }}
          </button>
          <RouterLink :to="`/accounts/${id}`" class="btn btn-outline">Cancelar</RouterLink>
        </div>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { accountsApi, paymentMethodsApi } from '@/api'

const route  = useRoute()
const router = useRouter()
const id     = route.params.id as string

const form = ref({
  concept: '', amount: 0, issue_date: '',
  payment_method_id: '', notes: ''
})
const methods = ref<any[]>([])
const error   = ref('')
const loading = ref(true)
const saving  = ref(false)

onMounted(async () => {
  const [{ data: acc }, { data: m }] = await Promise.all([
    accountsApi.get(id),
    paymentMethodsApi.list(),
  ])
  form.value.concept           = acc.concept
  form.value.amount            = parseFloat(acc.amount)
  form.value.issue_date        = acc.issue_date
  form.value.payment_method_id = acc.payment_method_id || ''
  form.value.notes             = acc.notes || ''
  methods.value = m
  loading.value = false
})

async function save() {
  error.value = ''
  saving.value = true
  try {
    const payload: any = {
      concept:    form.value.concept,
      amount:     form.value.amount,
      issue_date: form.value.issue_date,
      notes:      form.value.notes || undefined,
    }
    if (form.value.payment_method_id) payload.payment_method_id = form.value.payment_method_id
    await accountsApi.update(id, payload)
    router.push(`/accounts/${id}`)
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Error al guardar'
  } finally {
    saving.value = false
  }
}
</script>
