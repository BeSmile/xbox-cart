import type { FieldProps } from 'formik';
import React from 'react';

export type ProFormItemProps = FieldProps & { placeholder?: string; label?: React.ReactNode }