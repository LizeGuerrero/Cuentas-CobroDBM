<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <h1>Reportes</h1>
      <button @click="exportCsv" class="btn btn-outline">⬇ Exportar todo (CSV)</button>
    </div>

    <div class="card" style="margin-bottom:1.25rem;">
      <h2 style="margin-bottom:1rem;">Resumen por usuario</h2>
      <div v-if="loading" style="text-align:center; padding:2rem; color:var(--text-muted);">Cargando...</div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Usuario</th>
              <th>Email</th>
              <th>Total emitidas</th>
              <th>Pagadas</th>
              <th>Pendientes</th>
              <th>Monto total</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in byUser" :key="r.email">
              <td><strong>{{ r.usuario }}</strong></td>
              <td style="color:var(--text-muted);">{{ r.email }}</td>
              <td>{{ r.total }}</td>
              <td style="color:var(--success);">{{ r.pagadas }}</td>
              <td style="color:var(--warning);">{{ r.pendientes }}</td>
              <td style="font-weight:600;">{{ formatCOP(r.monto_total) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { reportsApi, accountsApi } from '@/api'

const byUser  = ref<any[]>([])
const loading = ref(true)

onMounted(async () => {
  const { data } = await reportsApi.byUser()
  byUser.value  = data.reporte_por_usuario
  loading.value = false
})

function formatCOP(v: number | null): string {
  if (!v) return '—'
  return new Intl.NumberFormat('es-CO', {
    style: 'currency', currency: 'COP', maximumFractionDigits: 0
  }).format(v)
}

async function exportCsv() {
  const { data } = await accountsApi.exportCsv()
  const blob = new Blob([data], { type: 'text/csv' })
  const url  = URL.createObjectURL(blob)
  const a    = document.createElement('a')
  a.href = url; a.download = 'reporte_cuentas.csv'; a.click()
  URL.revokeObjectURL(url)
}
</script>
