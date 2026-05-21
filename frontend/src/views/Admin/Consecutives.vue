<template>
  <div>
    <h1 style="margin-bottom:1.25rem;">Configuración de consecutivos</h1>

    <div class="card" style="margin-bottom:1.25rem;">
      <p style="color:var(--text-muted); font-size:.875rem;">
        Los consecutivos se asignan automáticamente y de forma atómica al crear una cuenta.
        Configura el prefijo, número inicial y formato para cada tipo de documento.
      </p>
    </div>

    <div class="card" style="margin-bottom:1.25rem;">
      <h2 style="margin-bottom:1rem;">Consecutivos actuales</h2>
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Tipo</th>
              <th>Prefijo</th>
              <th>Número actual</th>
              <th>Siguiente</th>
              <th>Relleno (pad)</th>
              <th>Reinicio anual</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="c in consecutives" :key="c.id">
              <td style="text-transform:capitalize; font-weight:600;">{{ c.doc_type }}</td>
              <td><code>{{ c.prefix }}</code></td>
              <td>{{ c.current_number }}</td>
              <td>
                <code style="background:#f0fdf4; color:#065f46; padding:.2rem .4rem; border-radius:4px;">
                  {{ c.prefix }}-{{ String(c.current_number + 1).padStart(c.padding, '0') }}
                </code>
              </td>
              <td>{{ c.padding }} dígitos</td>
              <td>
                <span :class="c.reset_yearly ? 'badge-pagada' : 'badge-anulada'" class="badge">
                  {{ c.reset_yearly ? 'Sí' : 'No' }}
                </span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Formulario de configuración -->
    <div class="card">
      <h2 style="margin-bottom:1rem;">Configurar consecutivo</h2>
      <div v-if="saveMsg" class="alert alert-success">{{ saveMsg }}</div>
      <div v-if="saveErr" class="alert alert-error">{{ saveErr }}</div>

      <form @submit.prevent="save" style="display:grid; grid-template-columns:repeat(auto-fit,minmax(180px,1fr)); gap:1rem; align-items:end;">
        <div class="form-group" style="margin:0;">
          <label>Tipo de documento *</label>
          <select v-model="form.doc_type" required>
            <option value="honorarios">Honorarios</option>
            <option value="servicios">Servicios</option>
            <option value="bienes">Bienes</option>
            <option value="arrendamientos">Arrendamientos</option>
          </select>
        </div>
        <div class="form-group" style="margin:0;">
          <label>Prefijo *</label>
          <input v-model="form.prefix" required maxlength="10" placeholder="CC" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Número inicial</label>
          <input v-model.number="form.start_number" type="number" min="0" placeholder="1" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Dígitos (padding)</label>
          <input v-model.number="form.padding" type="number" min="1" max="10" placeholder="6" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Reinicio anual</label>
          <select v-model="form.reset_yearly">
            <option :value="false">No</option>
            <option :value="true">Sí (cada enero)</option>
          </select>
        </div>
        <div>
          <button type="submit" class="btn btn-primary" :disabled="saving">
            {{ saving ? 'Guardando...' : 'Guardar' }}
          </button>
        </div>
      </form>

      <div v-if="form.prefix && form.start_number" style="margin-top:1rem; padding:1rem; background:#f0fdf4; border-radius:var(--radius);">
        <div style="font-size:.8rem; color:var(--text-muted);">Vista previa del primer consecutivo:</div>
        <div style="font-size:1.3rem; font-weight:700; color:#065f46; margin-top:.25rem;">
          {{ form.prefix }}-{{ String(form.start_number).padStart(form.padding, '0') }}
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { consecutivesApi } from '@/api'

const consecutives = ref<any[]>([])
const saving  = ref(false)
const saveMsg = ref('')
const saveErr = ref('')

const form = ref({
  doc_type:     'honorarios',
  prefix:       'CC',
  start_number: 1,
  padding:      6,
  reset_yearly: false,
})

onMounted(async () => {
  const { data } = await consecutivesApi.list()
  consecutives.value = data
})

async function save() {
  saveMsg.value = ''
  saveErr.value = ''
  saving.value  = true
  try {
    const { data } = await consecutivesApi.upsert(form.value)
    saveMsg.value = data.mensaje
    // Recargar lista
    const { data: list } = await consecutivesApi.list()
    consecutives.value = list
  } catch (e: any) {
    saveErr.value = e.response?.data?.error || 'Error al guardar'
  } finally {
    saving.value = false
  }
}
</script>
