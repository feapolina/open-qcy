import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { AudioLines, Battery, Bluetooth, ChevronDown, Ear, Gamepad2, RefreshCw, Search } from 'lucide-react'
import { AnimatePresence, motion, useReducedMotion } from 'motion/react'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import './index.css'

const labels = { normal: 'Normal', barulho: 'Barulho', adaptavel: 'Adaptável', transparencia: 'Transparência' }
type Mode = keyof typeof labels
const modes = Object.keys(labels) as Mode[]
type Settings = { ble_address: string; audio_address: string; restore: boolean; battery_alert: boolean; preferred_mode: Mode }
type DeviceStatus = { mode: string; battery: number | null; eq_preset: number | null; game_mode: boolean | null }
const presets = [
  { id: 1, name: 'Padrão', gradient: 'linear-gradient(145deg, #b74448, #593597 48%, #12687c)' },
  { id: 2, name: 'Pop', gradient: 'linear-gradient(145deg, #9a286a, #6e3693 48%, #314c94)' },
  { id: 3, name: 'Graves', gradient: 'linear-gradient(145deg, #a14a20, #8f2e57 54%, #4e226e)' },
  { id: 4, name: 'Rock', gradient: 'linear-gradient(145deg, #53328c, #303e7c 52%, #1c637e)' },
  { id: 5, name: 'Suave', gradient: 'linear-gradient(145deg, #33637f, #316568 54%, #28554f)' },
]
const empty: Settings = { ble_address: '', audio_address: '', restore: false, battery_alert: false, preferred_mode: 'adaptavel' }
const photo = new URL('./assets/qcy-h3.png', import.meta.url).href

function greeting(hour: number) {
  if (hour < 5) return 'Olá!'
  if (hour < 12) return 'Bom dia!'
  if (hour < 18) return 'Boa tarde!'
  return 'Boa noite!'
}

function App() {
  const [settings, setSettings] = useState(empty)
  const [device, setDevice] = useState<DeviceStatus | null>(null)
  const [salutation] = useState(() => greeting(new Date().getHours()))
  const [busy, setBusy] = useState('Carregando preferências…')
  const [error, setError] = useState('')
  const battery = device?.battery ?? null
  const currentPreset = presets.findIndex(preset => preset.id === device?.eq_preset)
  const nextPreset = presets[(currentPreset + 1) % presets.length]
  const eqReady = device?.eq_preset != null
  const eqLabel = presets[currentPreset]?.name ?? (eqReady ? 'Outro preset' : device ? 'Consultar EQ' : 'Sem conexão')
  const reduceMotion = useReducedMotion()
  const currentMode = device?.mode as Mode | undefined
  const nextMode = modes[((currentMode ? modes.indexOf(currentMode) : -1) + 1) % modes.length]

  useEffect(() => {
    void run('Carregando preferências…', async () => {
      const value = await invoke<Settings>('load_settings')
      setSettings(value)
      await connectDevice(value)
    }, true)
  }, [])

  useEffect(() => {
    const subscriptions = [
      listen<DeviceStatus | null>('qcy-status', ({ payload }) => setDevice(payload)),
      listen<string>('qcy-error', ({ payload }) => setError(payload)),
      listen<Mode>('qcy-preferred', ({ payload }) => setSettings(previous => ({ ...previous, preferred_mode: payload }))),
    ]
    for (const subscription of subscriptions) void subscription.catch(() => {})
    return () => {
      for (const subscription of subscriptions) void subscription.then(unlisten => unlisten()).catch(() => {})
    }
  }, [])

  async function run(message: string, operation: () => Promise<void>, resetsConnection = false) {
    setError('')
    setBusy(message)
    try {
      await operation()
    } catch (error) {
      if (resetsConnection) setDevice(null)
      setError(String(error))
    } finally {
      setBusy('')
    }
  }

  async function connectDevice(value: Settings) {
    const savedAddress = value.ble_address.trim()
    setBusy(savedAddress ? 'Conectando ao fone…' : 'Procurando e conectando ao QCY H3…')
    const address = savedAddress || await invoke<string>('discover')
    const updated = { ...value, ble_address: address, audio_address: value.audio_address.trim() }
    setSettings(updated)
    setDevice(await invoke<DeviceStatus>('connect', { settings: updated }))
  }

  function connect() {
    void run('Conectando ao fone…', () => connectDevice(settings), true)
  }

  function refresh(selected?: Mode) {
    void run(selected ? 'Aplicando e confirmando o modo…' : 'Consultando o fone…', async () => {
      setDevice(await invoke<DeviceStatus>('refresh', { mode: selected ?? null }))
      if (selected) setSettings(previous => ({ ...previous, preferred_mode: selected }))
    }, true)
  }

  function changeEq() {
    if (busy || !device) return
    void run(eqReady ? 'Aplicando preset de EQ…' : 'Consultando o equalizador…', async () => {
      try {
        const eq_preset = await invoke<number>('set_eq', { preset: eqReady ? nextPreset.id : null })
        setDevice(previous => previous && { ...previous, eq_preset })
      } catch (error) {
        setDevice(previous => previous && { ...previous, eq_preset: null })
        throw error
      }
    })
  }

  function toggleGameMode() {
    if (busy || !device) return
    void run('Confirmando Game Mode…', async () => {
      try {
        const game_mode = await invoke<boolean>('toggle_game_mode')
        setDevice(previous => previous && { ...previous, game_mode })
      } catch (error) {
        setDevice(previous => previous && { ...previous, game_mode: null })
        throw error
      }
    })
  }

  return (
    <main className="mx-auto max-w-5xl px-4 py-5 sm:px-6 sm:py-6">
      <div className="grid items-start gap-4 sm:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
        <section className="device-card flex min-w-0 flex-col rounded-[2rem] border border-border p-6 sm:p-7" aria-labelledby="greeting">
          <h1 id="greeting" className="text-[clamp(2.75rem,7vw,4rem)] leading-[0.98] font-bold tracking-[-0.075em]">{salutation}</h1>
          <p className="mt-3 text-sm font-semibold text-muted-foreground">QCY H3</p>
          <div className="mx-auto w-full max-w-[28rem] overflow-hidden">
            <img src={photo} alt="QCY H3 preto em vista de três quartos" width={800} height={800} className="w-full scale-125" />
          </div>
          <div className="mx-auto flex min-h-11 flex-wrap items-center justify-center gap-2.5 rounded-full border border-border bg-card px-4 py-2 text-sm font-semibold" aria-live="polite">
            {battery === null
              ? <Battery size={22} aria-hidden />
              : <span className="battery-gauge" aria-hidden><meter min={0} max={100} value={battery} /></span>}
            {battery !== null ? <span><span className="sr-only">Bateria </span>{battery}%</span> : device ? 'Bateria indisponível' : 'Conecte para ver a bateria'}
          </div>
          <p className="mt-3 flex items-center justify-center gap-2 text-xs font-semibold text-muted-foreground" role="status">
            <span className={`size-2 rounded-full ${device ? 'bg-emerald-600' : 'bg-muted-foreground'}`} aria-hidden />
            {device ? 'Conectado' : 'Desconectado'}
          </p>
        </section>

        <div className="grid min-w-0 gap-4">
          <section className="space-y-3 rounded-3xl border border-border bg-card p-5" aria-labelledby="connection">
            <h2 id="connection" className="flex items-center gap-2.5 font-semibold"><Bluetooth size={18} aria-hidden /> Conexão Bluetooth</h2>
            <fieldset disabled={!!busy} className="min-w-0 space-y-2">
              <Button className="h-11 w-full" onClick={connect}><Bluetooth size={16} aria-hidden /> {device ? 'Reconectar' : 'Conectar'}</Button>
              <details className="group">
                <summary className="flex min-h-11 cursor-pointer list-none items-center justify-between gap-2 rounded-md text-sm font-medium text-muted-foreground">
                  Endereços Bluetooth <ChevronDown size={16} className="group-open:rotate-180" aria-hidden />
                </summary>
                <div className="grid gap-3 pt-1">
                  <label className="space-y-1.5 text-sm">
                    <span>Endereço BLE de controle</span>
                    <Input className="h-11" value={settings.ble_address} onChange={e => setSettings({ ...settings, ble_address: e.target.value })} placeholder="Detecção automática" spellCheck={false} />
                  </label>
                  <label className="space-y-1.5 text-sm">
                    <span>Endereço Bluetooth de áudio</span>
                    <Input className="h-11" value={settings.audio_address} onChange={e => setSettings({ ...settings, audio_address: e.target.value })} placeholder="Opcional no Windows" spellCheck={false} />
                  </label>
                  <Button className="h-11" variant="outline" onClick={() => void run('Procurando QCY H3…', async () => {
                    const address = await invoke<string>('discover')
                    setSettings(previous => ({ ...previous, ble_address: address }))
                  })}><Search size={16} aria-hidden /> Buscar endereço BLE</Button>
                </div>
              </details>
            </fieldset>
          </section>

          <button
            type="button"
            className="flex min-h-32 w-full items-center justify-between gap-4 rounded-[1.75rem] bg-card px-6 py-5 text-left transition-colors enabled:hover:bg-accent/60 enabled:active:bg-accent aria-disabled:cursor-wait"
            disabled={!device}
            aria-disabled={device ? !!busy : undefined}
            aria-labelledby="anc-label"
            aria-describedby="anc-mode anc-action"
            onClick={() => { if (!busy) refresh(nextMode) }}
          >
            <span>
              <span id="anc-label" className="block text-xl leading-tight font-bold tracking-tight">Som<br />ambiente</span>
              <span id="anc-mode" className="mt-1.5 block text-sm font-medium text-muted-foreground" aria-live="polite">
                {currentMode ? labels[currentMode] ?? currentMode : 'Sem conexão'}
              </span>
              <span id="anc-action" className="sr-only">{device ? `Trocar para ${labels[nextMode]}` : 'Conecte o fone para trocar de modo'}</span>
            </span>
            <Ear size={25} className="shrink-0" aria-hidden />
          </button>
          <div className="grid grid-cols-2 gap-3">
            <button
              type="button"
              className="eq-card relative isolate flex min-h-44 min-w-0 flex-col items-start overflow-hidden rounded-[1.75rem] bg-primary px-4 py-5 text-left text-white lg:px-6"
              disabled={!device}
              aria-disabled={device ? !!busy : undefined}
              aria-labelledby="eq-label"
              aria-describedby="eq-preset eq-action"
              onClick={changeEq}
            >
              {presets.map((preset, index) => (
                <motion.span
                  key={preset.id}
                  aria-hidden
                  className="absolute inset-0 -z-10"
                  style={{ backgroundImage: preset.gradient }}
                  initial={false}
                  animate={{ opacity: index === Math.max(currentPreset, 0) ? 1 : 0 }}
                  transition={{ duration: reduceMotion ? 0 : 0.32, ease: 'easeInOut' }}
                />
              ))}
              <span id="eq-label" className="text-xl font-bold">EQ</span>
              <span id="eq-preset" className="sr-only" aria-live="polite">{eqLabel}</span>
              <span id="eq-action" className="sr-only">{eqReady ? `Trocar para ${nextPreset.name}` : ''}</span>
              <AnimatePresence initial={false}>
                <motion.span
                  key={eqLabel}
                  aria-hidden
                  className="absolute inset-x-4 top-14 text-sm font-medium lg:inset-x-6"
                  initial={{ opacity: 0, y: reduceMotion ? 0 : 8 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: reduceMotion ? 0 : -8 }}
                  transition={{ duration: reduceMotion ? 0 : 0.22 }}
                >{eqLabel}</motion.span>
              </AnimatePresence>
              <AudioLines size={24} className="mt-auto self-end" aria-hidden />
            </button>
            <button
              type="button"
              className="flex min-h-44 min-w-0 flex-col items-start rounded-[1.75rem] bg-card px-4 py-5 text-left transition-colors enabled:hover:bg-accent/60 enabled:active:bg-accent aria-disabled:cursor-wait lg:px-6"
              disabled={!device}
              aria-disabled={device ? !!busy : undefined}
              aria-labelledby="game-label"
              aria-describedby="game-status"
              aria-pressed={device?.game_mode ?? undefined}
              onClick={toggleGameMode}
            >
              <span id="game-label" className="text-lg leading-tight font-bold tracking-tight sm:text-xl">Game Mode</span>
              <span id="game-status" className="mt-2 text-sm font-medium text-muted-foreground" aria-live="polite">
                {device?.game_mode === true ? 'Ativado' : device?.game_mode === false ? 'Desativado' : device ? 'Não confirmado' : 'Sem conexão'}
              </span>
              <Gamepad2 size={24} className="mt-auto self-end" aria-hidden />
            </button>
          </div>
          <details className="group px-2">
            <summary className="flex min-h-11 cursor-pointer list-none items-center justify-between gap-2 rounded-md text-sm font-medium text-muted-foreground">
              Opções de som <ChevronDown size={16} className="group-open:rotate-180" aria-hidden />
            </summary>
            <fieldset disabled={!!busy || !device} className="min-w-0 space-y-2 pb-2">
              <label className="flex min-h-11 items-center gap-2.5 text-sm">
                <input type="checkbox" className="size-4 shrink-0 accent-primary" checked={settings.restore} onChange={event => {
                  const restore = event.target.checked
                  void run('Salvando preferência…', async () => {
                    await invoke('set_restore', { restore })
                    setSettings(previous => ({ ...previous, restore }))
                  })
                }} />
                Restaurar modo preferido ao conectar
              </label>
              <Button className="h-11 rounded-xl" variant="outline" onClick={() => refresh()}><RefreshCw size={16} aria-hidden /> Consultar</Button>
            </fieldset>
            <label className="flex min-h-11 items-center gap-2.5 text-sm">
              <input
                type="checkbox"
                className="size-4 shrink-0 accent-primary"
                checked={settings.battery_alert}
                disabled={!!busy || !settings.ble_address}
                onChange={event => {
                  const enabled = event.target.checked
                  void run('Salvando aviso de bateria…', async () => {
                    await invoke('set_battery_alert', { enabled })
                    setSettings(previous => ({ ...previous, battery_alert: enabled }))
                  })
                }}
              />
              Avisar quando a bateria chegar a 20%
            </label>
          </details>
          <div aria-live="polite" className="wrap-anywhere text-sm">
            {error ? <p className="rounded-xl bg-red-50 px-4 py-3 text-red-800">{error}</p> : busy && <p className="px-1 text-muted-foreground">{busy}</p>}
          </div>
        </div>
      </div>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<App />)
