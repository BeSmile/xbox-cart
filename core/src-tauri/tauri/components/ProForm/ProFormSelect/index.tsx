import React from 'react'
import { ProFormItemProps } from '@/components/ProForm/types'
import { FormField, Input } from '@/node_modules/semantic-ui-react'
import ProFormItem from '../ProFormItem'
import { Select } from 'semantic-ui-react'

export const ProFormSelect = (Component: any): React.FC<ProFormItemProps> =>
  function Compt({ field, form, ...props }) {
    const { errors, touched } = form
    const { placeholder, label } = props
    const { name } = field
    return (
      <FormField error={touched?.[name] && errors?.[name]}>
        {label && <label>{label}</label>}
        <Component placeholder={placeholder} {...field} />
      </FormField>
    )
  }
