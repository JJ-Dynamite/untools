'use client'
import { useState, useEffect } from 'react'
export default function Home() {
  const [models, setModels] = useState<any[]>([])
  const [selected, setSelected] = useState<any>(null)
  useEffect(() => { fetch('/api/models').then(r => r.json()).then(setModels) }, [])
  const open = async (id: string) => {
    const res = await fetch(`/api/models/${id}`)
    const data = await res.json()
    setSelected(data)
  }
  return (
    <main className="min-h-screen p-8">
      <div className="max-w-4xl mx-auto">
        <h1 className="text-5xl font-bold mb-2 bg-gradient-to-r from-violet-400 to-purple-600 bg-clip-text text-transparent">Untools</h1>
        <p className="text-gray-400 mb-8">Mental models & thinking tools</p>
        {selected ? (
          <div>
            <button onClick={() => setSelected(null)} className="mb-4 text-violet-400 hover:text-violet-300">← Back</button>
            <h2 className="text-3xl font-bold mb-2">{selected.icon} {selected.name}</h2>
            <p className="text-gray-400 mb-4">{selected.description}</p>
            <div className="bg-white/10 backdrop-blur-sm rounded-xl p-6 border border-white/20 whitespace-pre-wrap markdown">{selected.content}</div>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {models.map((model: any) => (
              <div key={model.id} onClick={() => open(model.id)} className="bg-white/10 backdrop-blur-sm rounded-xl p-4 border border-white/20 cursor-pointer hover:scale-105 transition">
                <div className="flex items-center gap-3">
                  <span className="text-3xl">{model.icon}</span>
                  <div>
                    <h3 className="font-semibold">{model.name}</h3>
                    <p className="text-sm text-gray-400">{model.description}</p>
                  </div>
                </div>
                <span className="text-xs px-2 py-1 bg-violet-500/20 text-violet-300 rounded-full mt-2 inline-block">{model.category}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </main>
  )
}
