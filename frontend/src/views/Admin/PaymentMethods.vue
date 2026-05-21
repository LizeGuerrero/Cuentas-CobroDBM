<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <h1>Formas de pago</h1>
      <button @click="showForm = true" class="btn btn-primary">+ Nueva forma de pago</button>
    </div>

    <div v-if="showForm" class="card" style="margin-bottom:1.25rem;">
      <h2 style="margin-bottom:1rem;">Nueva forma de pago</h2>
      <form @submit.prevent="create" style="display:flex; gap:.75rem; align-items:flex-end; flex-wrap:wrap;">
        <div class="form-group" style="margin:0; flex:1; min-width:180px;">
          <label>Nombre *</label>
          <input v-model="newForm.name" required placeholder="Efectivo sede norte" />
        </div>
        <div class="form-group" style="margin:0; flex:1; min-width:180px;">
          <label>Descripción</label>
          <input v-model="newForm.description" placeholder="Opcional" />
        </div>
        <button type="submit" class="btn btn-primary">Guardar</button>
        <button type="button" @click="showForm = false" class="btn btn-outline">Cancelar</button>
      </form>
    </div>

    <div class="card" style="margin-bottom:1.25rem;">
      <h2 style="margin-bottom:1rem;">Formas de pago configuradas</h2>
      <div class="table-wrap">
        <table>
          <thead><tr><th>Nombre</th><th>Descripción</th><th>Acciones</th></tr></thead>
          <tbody>
            <tr v-for="m in methods" :key="m.id">
              <td><strong>{{ m.name }}</strong></td>
              <td style="color:var(--text-muted);">{{ m.description || '—' }}</td>
              <td>
                <button @click="remove(m.id)" class="btn btn-sm"
                        style="background:var(--danger); color:#fff; border-color:var(--danger);">
                  Eliminar
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <div class="card">
      <h2 style="margin-bottom:.75rem;">Asignar forma de pago predeterminada a usuario</h2>
      <p style="font-size:.875rem; color:var(--text-muted); margin-bottom:1rem;">
        La forma de pago predeterminada se autocompleta al crear una cuenta de cobro.
      </p>
      <form @submit.prevent="assign" style="display:flex; gap:.75rem; align-items:flex-end; flex-wrap:wrap;">
        <div class="form-group" style="margin:0; flex:1;">
          <label>Usuario</label>
          <select v-model="assignForm.user_id" required>
            <option value="">Seleccionar usuario...</option>
            <option v-for="u in users" :key="u.id" :value="u.id">{{ u.full_name }}</option>
          </select>
        </div>
        <div class="form-group" style="margin:0; flex:1;">
          <label>Forma de pago predeterminada</label>
          <select v-model="assignForm.payment_method_id" required>
            <option value="">Seleccionar...</option>
            <option v-for="m in methods" :key="m.id" :value="m.id">{{ m.name }}</option>
          </select>
        </div>
        <button type="submit" class="btn btn-primary">Asignar</button>
      </form>
      <div v-if="assignMsg" class="alert alert-success" style="margin-top:.75rem;">{{ assignMsg }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { paymentMethodsApi, usersApi } from '@/api'

const methods  = ref<any[]>([])
const users    = ref<any[]>([])
const showForm = ref(false)
const assignMsg = ref('')
const newForm  = ref({ name: '', description: '' })
const assignForm = ref({ user_id: '', payment_method_id: '', is_default: true })

onMounted(async () => {
  const [{ data: m }, { data: u }] = await Promise.all([
    paymentMethodsApi.list(),
    usersApi.list(),
  ])
  methods.value = m
  users.value   = u
})

async function create() {
  await paymentMethodsApi.create(newForm.value)
  const { data } = await paymentMethodsApi.list()
  methods.value = data
  showForm.value = false
  newForm.value = { name: '', description: '' }
}

async function remove(id: string) {
  if (!confirm('¿Eliminar esta forma de pago?')) return
  await paymentMethodsApi.delete(id)
  methods.value = methods.value.filter(m => m.id !== id)
}

async function assign() {
  await paymentMethodsApi.assignToUser(assignForm.value)
  assignMsg.value = 'Forma de pago asignada correctamente'
  setTimeout(() => assignMsg.value = '', 3000)
}
</script>
