import { FormikProps, useFormikContext } from '@/node_modules/formik'
import { useEffect } from 'react'

export const InitialForm = <T extends { [key: string]: any }>({
    values,
    defaultValues,
}: {
    values: FormikProps<T>['values']
    defaultValues: T
}) => {
    const { setValues } = useFormikContext()

    // eslint-disable-next-line react-hooks/rules-of-hooks
    useEffect(() => {
        const initFormData = JSON.parse(
            sessionStorage.getItem('xbox-form') || '{}',
        )
        void setValues(Object.assign(defaultValues, initFormData))
    }, [])
    // eslint-disable-next-line react-hooks/rules-of-hooks
    useEffect(() => {
        sessionStorage.setItem(
            'xbox-form',
            JSON.stringify(Object.assign(defaultValues, values)),
        )
    }, [values])

    return null
}
