import React from 'react';
import { Form } from 'semantic-ui-react';
import type { FormProps } from 'semantic-ui-react';

const FormLayout: React.FC<FormProps> = ({children, ...props}) => {
  return <Form  as='section' {...props}>{children}</Form>
}

export default FormLayout