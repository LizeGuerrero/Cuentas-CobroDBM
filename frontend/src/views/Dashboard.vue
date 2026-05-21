<template>
  <div>
    <!-- Contexto del sistema -->
    <div style="margin-bottom:1.25rem; padding:.75rem 1rem; background:#eff6ff;
                border:1px solid #bfdbfe; border-radius:var(--radius); font-size:.85rem; color:#1e40af;">
      <strong>Panel de gestión</strong> — Cuentas de cobro recibidas de terceros
      (proveedores, contratistas, acreedores). Documentos de soporte de pagos realizados por su empresa.
    </div>

    <!-- Métricas principales -->
    <div class="stats-grid" style="margin-bottom:1.5rem;">
      <div class="stat-card">
        <div class="stat-value">{{ stats.total_emitidas ?? '—' }}</div>
        <div class="stat-label">Total de cuentas</div>
      </div>
      <div class="stat-card">
        <div class="stat-value" style="color:var(--warning);">{{ stats.total_pendientes ?? '—' }}</div>
        <div class="stat-label">Créditos pendientes de pago</div>
      </div>
      <div class="stat-card">
        <div class="stat-value" style="color:var(--success);">{{ stats.total_pagadas ?? '—' }}</div>
        <div class="stat-label">Pagadas (contado + crédito)</div>
      </div>
      <div class="stat-card">
        <div class="stat-value" style="color:var(--danger);">{{ stats.total_anuladas ?? '—' }}</div>
        <div class="stat-label">Anuladas</div>
      </div>
      <div class="stat-card">
        <div class="stat-value" style="color:var(--warning);">{{ formatCOP(stats.monto_pendiente) }}</div>
        <div class="stat-label">Créditos por pagar a terceros</div>
      </div>
      <div class="stat-card">
        <div class="stat-value" style="color:var(--success);">{{ formatCOP(stats.monto_cobrado) }}</div>
        <div class="stat-label">Total pagado a terceros</div>
      </div>
    </div>

    <div style="display:grid; grid-template-columns:1fr 1fr; gap:1.25rem;">

      <!-- Cuentas recientes -->
      <div class="card">
        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1rem;">
          <h2>Cuentas recientes</h2>
          <RouterLink to="/accounts" class="btn btn-sm btn-outline">Ver todas →</RouterLink>
        </div>
        <div v-if="loading" style="text-align:center; padding:2rem; color:var(--text-muted);">
          Cargando...
        </div>
        <div v-else-if="recent.length === 0"
             style="text-align:center; padding:2rem; color:var(--text-muted);">
          Aún no hay cuentas de cobro registradas
        </div>
        <div v-else>
          <div v-for="a in recent" :key="a.consecutivo"
               style="display:flex; justify-content:space-between; align-items:center;
                      padding:.65rem 0; border-bottom:1px solid var(--border);">
            <div>
              <div style="font-weight:600; font-size:.875rem;">{{ a.consecutivo }}</div>
              <div style="font-size:.8rem; color:var(--text-muted);">{{ a.tercero || a.cliente }}</div>
            </div>
            <div style="text-align:right;">
              <div style="font-size:.875rem; font-weight:600;">{{ formatCOP(a.valor) }}</div>
              <span :class="'badge badge-' + a.estado">{{ a.estado }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Panel derecho -->
      <div style="display:flex; flex-direction:column; gap:1.25rem;">

        <!-- Por tipo de cuenta -->
        <div class="card">
          <h2 style="margin-bottom:1rem;">Por tipo de cuenta</h2>
          <div v-if="byType.length === 0" style="color:var(--text-muted); font-size:.875rem;">
            Sin datos aún
          </div>
          <div v-for="t in byType" :key="t.tipo"
               style="display:flex; justify-content:space-between; padding:.45rem 0;
                      border-bottom:1px solid var(--border); font-size:.875rem;">
            <span style="text-transform:capitalize;">{{ t.tipo }}</span>
            <div style="text-align:right;">
              <span style="font-weight:600;">{{ formatCOP(t.monto) }}</span>
              <span style="color:var(--text-muted); font-size:.8rem; margin-left:.4rem;">
                ({{ t.cantidad }} ctas.)
              </span>
            </div>
          </div>
        </div>

        <!-- Actividad por mes -->
        <div class="card">
          <h2 style="margin-bottom:1rem;">Pagos últimos 6 meses</h2>
          <div v-if="byMonth.length === 0" style="color:var(--text-muted); font-size:.875rem;">
            Sin datos aún
          </div>
          <div v-for="m in byMonth" :key="m.mes"
               style="display:flex; justify-content:space-between; padding:.45rem 0;
                      border-bottom:1px solid var(--border); font-size:.875rem;">
            <span>{{ formatMes(m.mes) }}</span>
            <div style="text-align:right;">
              <span style="font-weight:600;">{{ formatCOP(m.monto) }}</span>
              <span style="color:var(--text-muted); font-size:.8rem; margin-left:.4rem;">
                ({{ m.cantidad }})
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Acciones rápidas -->
    <div class="card" style="margin-top:1.25rem;">
      <h2 style="margin-bottom:.75rem;">Acciones rápidas</h2>
      <div style="display:flex; gap:.75rem; flex-wrap:wrap;">
        <RouterLink to="/accounts/new" class="btn btn-primary">
          + Registrar cuenta de cobro
        </RouterLink>
        <RouterLink to="/terceros/new" class="btn btn-outline">
          + Registrar tercero
        </RouterLink>
        <RouterLink to="/accounts?status=pendiente&payment_type=credito"
                    class="btn btn-outline"
                    style="color:var(--warning); border-color:var(--warning);">
          ⚠ Créditos por pagar ({{ stats.total_pendientes ?? 0 }})
        </RouterLink>
        <RouterLink to="/reports" class="btn btn-outline">
          📊 Reportes
        </RouterLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import { reportsApi } from '@/api'

const loading  = ref(true)
const stats    = ref<any>({})
const recent   = ref<any[]>([])
const byType   = ref<any[]>([])
const byMonth  = ref<any[]>([])

onMounted(async () => {
  try {
    const { data } = await reportsApi.dashboard()
    stats.value   = data.stats
    recent.value  = data.actividad_reciente
    byType.value  = data.por_tipo
    byMonth.value = data.por_mes
  } finally {
    loading.value = false
  }
})

function formatCOP(v: number | null | undefined): string {
  if (v == null) return '—'
  return new Intl.NumberFormat('es-CO', {
    style: 'currency', currency: 'COP', maximumFractionDigits: 0
  }).format(v)
}

function formatMes(mes: string): string {
  if (!mes) return ''
  const [year, month] = mes.split('-')
  const meses = ['Ene','Feb','Mar','Abr','May','Jun','Jul','Ago','Sep','Oct','Nov','Dic']
  return `${meses[parseInt(month) - 1]} ${year}`
}
</script>
