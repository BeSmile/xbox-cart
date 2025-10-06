import React from 'react'
import loadingGif from '@/app/assets/icon/loading.gif'
import Image from 'next/image'

export const Spinner: React.FC<{
    loading?: boolean
    children?: React.ReactNode
}> = ({ children, loading }) => {
    return (
        <div className="relative">
            {loading && (
                <div
                    className=" absolute"
                    style={{
                        top: 0,
                        left: 0,
                        right: 0,
                        bottom: 0,
                    }}
                >
                    <div
                        className="flex"
                        style={{
                            height: '100%',
                            width: '100%',
                            alignItems: 'center',
                            justifyContent: 'center',
                        }}
                    >
                        <Image
                            width={64}
                            height={64}
                            src={loadingGif}
                            alt="loading"
                        />
                    </div>
                </div>
            )}

            {children}
        </div>
    )
}
