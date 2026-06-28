import { NextRequest, NextResponse } from 'next/server'
export async function GET(req: NextRequest, { params }: { params: { id: string } }) {
  const res = await fetch(`http://localhost:3001/models/${params.id}`)
  return NextResponse.json(await res.json())
}
