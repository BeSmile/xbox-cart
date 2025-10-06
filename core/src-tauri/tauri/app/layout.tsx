import type { Metadata } from 'next'
import { Inter } from 'next/font/google'
import './globals.css'
import 'semantic-ui-css/semantic.min.css'
import 'react-toastify/ReactToastify.css'

const inter = Inter({ subsets: ['latin'] })

export const metadata: Metadata = {
    title: 'Xbox',
    description: 'php天下第一',
}

export default function RootLayout({
    children,
}: Readonly<{
    children: React.ReactNode
}>) {
    return (
        <html lang="en">
            <body className={inter.className}>{children}</body>
        </html>
    )
}
