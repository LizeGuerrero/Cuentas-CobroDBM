<template>
  <div style="max-width:580px;">
    <div style="display:flex; align-items:center; gap:1rem; margin-bottom:1.5rem;">
      <RouterLink to="/terceros" class="btn btn-outline btn-sm">← Volver</RouterLink>
      <h1>{{ isEdit ? 'Editar tercero' : 'Registrar tercero' }}</h1>
    </div>

    <div class="card" style="margin-bottom:1rem; background:#eff6ff; border-color:#bfdbfe;">
      <p style="font-size:.8rem; color:#1e40af; margin:0;">
        Registra aquí la persona natural o empresa que recibirá el pago.
        Estos datos aparecerán en la cuenta de cobro generada.
      </p>
    </div>

    <div v-if="error" class="alert alert-error">{{ error }}</div>

    <div class="card">
      <form @submit.prevent="save">
        <div class="form-group">
          <label>Nombre completo / Razón social *</label>
          <input v-model="form.full_name" required
                 placeholder="Ej: Juan Carlos Pérez López" />
        </div>

        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem;">
          <div class="form-group">
            <label>Tipo de identificación *</label>
            <select v-model="form.id_type" required>
              <option value="CC">Cédula de ciudadanía (CC)</option>
              <option value="NIT">NIT (empresa)</option>
              <option value="CE">Cédula de extranjería (CE)</option>
              <option value="PAS">Pasaporte</option>
              <option value="NUIP">NUIP</option>
            </select>
          </div>
          <div class="form-group">
            <label>Número de identificación *</label>
            <input v-model="form.id_number" required
                   :placeholder="form.id_type === 'NIT' ? '900.123.456-1' : '12345678'" />
          </div>
        </div>

        <div class="form-group">
          <label>Dirección</label>
          <input v-model="form.address"
                 placeholder="Calle 10 # 20-30, Bogotá" />
        </div>

        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem;">
          <div class="form-group">
            <label>Teléfono / Celular</label>
            <input v-model="form.phone" type="tel"
                   placeholder="300 123 4567" />
          </div>
          <div class="form-group">
            <label>Correo electrónico</label>
            <input v-model="form.email" type="email"
                   placeholder="tercero@correo.com" />
          </div>
        </div>

        <div style="display:flex; gap:.75rem; margin-top:.5rem;">
          <button type="submit" class="btn btn-primary" :disabled="loading">
            {{ loading ? 'Guardando...' : (isEdit ? 'Actualizar tercero' : 'Registrar tercero') }}
          </button>
          <RouterLink to="/terceros" class="btn btn-outline">Cancelar</RouterLink>
        </div>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { tercerosApi } from '@/api'

const route  = useRoute()
const router = useRouter()
const id     = route.params.id as string | undefined
const isEdit = computed(() => !!id && id !== 'new')

const form = ref({
  full_name: '', id_type: 'CC', id_number: '',
  address: '', phone: '', email: ''
})
const error   = ref('')
const loading = ref(false)

onMounted(async () => {
  if (isEdit.value && id) {
    try {
      const { data } = await tercerosApi.get(id)
      Object.assign(form.value, data)
    } catch (e: any) {
      error.value = 'Error cargando datos del tercero'
    }
  }
})

async function save() {
  error.value = ''
  if (!form.value.full_name?.trim()) { error.value = 'El nombre es obligatorio'; return }
  if (!form.value.id_number?.trim()) { error.value = 'El número de identificación es obligatorio'; return }

  loading.value = true
  try {
    if (isEdit.value && id) {
      await tercerosApi.update(id, form.value)
    } else {
      await tercerosApi.create(form.value)
    }
    router.push('/terceros')
  } catch (e: any) {
    const msg = e.response?.data?.error
    if (e.response?.status === 409) {
      error.value = 'Ya existe un tercero con ese número de identificación'
    } else {
      error.value = msg || 'Error al guardar el tercero'
    }
  } finally {
    loading.value = false
  }
}
</script>
