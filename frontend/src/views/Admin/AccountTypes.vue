<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <div>
        <h1>Tipos de cuenta de cobro</h1>
        <p style="color:var(--text-muted); font-size:.875rem; margin-top:.25rem;">
          Clasifica las cuentas según la naturaleza del pago
        </p>
      </div>
      <button @click="openNew" class="btn btn-primary">+ Nuevo tipo</button>
    </div>

    <!-- Formulario crear/editar -->
    <div v-if="showForm" class="card" style="margin-bottom:1.25rem; border-color:var(--primary);">
      <h2 style="margin-bottom:1rem;">{{ editingId ? 'Editar tipo' : 'Nuevo tipo' }}</h2>
      <div v-if="formError" class="alert alert-error" style="margin-bottom:.75rem;">{{ formError }}</div>
      <form @submit.prevent="save" style="display:grid; grid-template-columns:1fr 1fr; gap:1rem; align-items:end;">
        <div class="form-group" style="margin:0;">
          <label>Nombre *</label>
          <input v-model="form.name" required autofocus
                 placeholder="Ej: Asesoría contable" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Descripción</label>
          <input v-model="form.description" placeholder="Descripción opcional" />
        </div>
        <div style="display:flex; gap:.75rem; grid-column:1/-1;">
          <button type="submit" class="btn btn-primary" :disabled="saving">
            {{ saving ? 'Guardando...' : (editingId ? 'Actualizar' : 'Crear tipo') }}
          </button>
          <button type="button" @click="cancelForm" class="btn btn-outline">Cancelar</button>
        </div>
      </form>
    </div>

    <!-- Lista de tipos -->
    <div class="card">
      <div v-if="loading" style="text-align:center; padding:3rem; color:var(--text-muted);">
        Cargando...
      </div>
      <div v-else-if="types.length === 0"
           style="text-align:center; padding:3rem; color:var(--text-muted);">
        <p>No hay tipos de cuenta configurados.</p>
        <button @click="openNew" class="btn btn-primary" style="margin-top:.75rem;">
          + Crear primer tipo
        </button>
      </div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Nombre</th>
              <th>Descripción</th>
              <th>Cuentas asociadas</th>
              <th>Estado</th>
              <th>Acciones</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="t in types" :key="t.id">
              <td><strong>{{ t.name }}</strong></td>
              <td style="color:var(--text-muted);">{{ t.description || '—' }}</td>
              <td>
                <span v-if="t.cuentas > 0"
                      class="badge badge-pendiente">
                  {{ t.cuentas }} cuenta{{ t.cuentas !== 1 ? 's' : '' }}
                </span>
                <span v-else style="color:var(--text-muted); font-size:.8rem;">Sin cuentas</span>
              </td>
              <td>
                <span :class="t.active ? 'badge-pagada' : 'badge-anulada'" class="badge">
                  {{ t.active ? 'Activo' : 'Inactivo' }}
                </span>
              </td>
              <td>
                <div style="display:flex; gap:.4rem;">
                  <button @click="editType(t)" class="btn btn-sm btn-outline">
                    Editar
                  </button>
                  <button
                    @click="deleteType(t)"
                    class="btn btn-sm"
                    :disabled="!t.puede_eliminar"
                    :title="!t.puede_eliminar
                      ? `No se puede eliminar: hay ${t.cuentas} cuenta(s) asociada(s)`
                      : 'Eliminar tipo'"
                    :style="t.puede_eliminar
                      ? 'background:var(--danger);color:#fff;border-color:var(--danger);'
                      : 'opacity:.4;cursor:not-allowed;'"
                  >
                    Eliminar
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <!-- Nota informativa -->
      <div style="margin-top:1rem; padding:.75rem; background:#f8f9fb;
                  border-radius:var(--radius); font-size:.8rem; color:var(--text-muted);">
        💡 Solo se pueden eliminar los tipos que <strong>no tienen cuentas de cobro asociadas</strong>.
        Si un tipo tiene cuentas, primero anula o reasigna esas cuentas.
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { accountTypesApi } from '@/api'

const types   = ref<any[]>([])
const loading = ref(true)
const saving  = ref(false)
const showForm = ref(false)
const editingId = ref<string | null>(null)
const formError = ref('')
const form = ref({ name: '', description: '' })

onMounted(loadTypes)

async function loadTypes() {
  loading.value = true
  try {
    const { data } = await accountTypesApi.listAll()
    types.value = data
  } finally {
    loading.value = false
  }
}

function openNew() {
  editingId.value = null
  form.value = { name: '', description: '' }
  formError.value = ''
  showForm.value = true
}

function editType(t: any) {
  editingId.value = t.id
  form.value = { name: t.name, description: t.description || '' }
  formError.value = ''
  showForm.value = true
}

function cancelForm() {
  showForm.value = false
  editingId.value = null
}

async function save() {
  formError.value = ''
  saving.value = true
  try {
    if (editingId.value) {
      await accountTypesApi.update(editingId.value, form.value)
    } else {
      await accountTypesApi.create(form.value)
    }
    showForm.value = false
    editingId.value = null
    await loadTypes()
  } catch (e: any) {
    const msg = e.response?.data?.error
    if (e.response?.status === 409) {
      formError.value = 'Ya existe un tipo con ese nombre'
    } else {
      formError.value = msg || 'Error al guardar'
    }
  } finally {
    saving.value = false
  }
}

async function deleteType(t: any) {
  if (!t.puede_eliminar) {
    alert(`No se puede eliminar "${t.name}": tiene ${t.cuentas} cuenta(s) de cobro asociada(s).\n\nPrimero anula o reasigna esas cuentas.`)
    return
  }
  if (!confirm(`¿Eliminar el tipo "${t.name}"?`)) return
  try {
    await accountTypesApi.delete(t.id)
    await loadTypes()
  } catch (e: any) {
    alert(e.response?.data?.error || 'Error al eliminar')
  }
}
</script>
