import './globals.css'
export const metadata = { title: 'Untools - Mental Models & Thinking Tools', description: 'Mental models & thinking tools' }
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (<html lang="en"><body className="antialiased">{children}</body></html>)
}
