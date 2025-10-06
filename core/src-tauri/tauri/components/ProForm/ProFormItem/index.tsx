import React from 'react'
import { FormField, Input } from '@/node_modules/semantic-ui-react'
import { ProFormItemProps } from '../types'
import { Dropdown, Label, TextArea } from 'semantic-ui-react'

Dropdown.displayName = 'Dropdown'

const ProFormItem = (Component: any): React.FC<ProFormItemProps> =>
  function Compt({ field, form, ...props }) {
    const { errors, touched } = form
    const { label, ...componentProps } = props
    const { name, onChange } = field
    const handleChange = (e: any, t: any) => {
      if (Component.displayName === 'Dropdown') {
        form.setFieldValue(name, t.value)
        return
      }
      onChange?.(e)
    }
    const errorMessage = errors?.[name] as string | undefined
    const error = touched?.[name] && !!errorMessage
    return (
      <FormField error={error}>
        {label && <label>{label}</label>}
        <Component {...field} {...componentProps} onChange={handleChange} />
        {error && (
          <Label pointing prompt>
            {errorMessage}
          </Label>
        )}
      </FormField>
    )
  }

export const ProFormInput: React.FC<ProFormItemProps> = ProFormItem(Input)

export const ProFormTextArea: React.FC<ProFormItemProps> = ProFormItem(TextArea)
export const ProFormDropdown: React.FC<ProFormItemProps> = ProFormItem(Dropdown)

export default ProFormItem
