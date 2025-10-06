'use client'
import React, { useEffect, useState } from 'react'
import { Formik, Form, Field, FormikConfig } from 'formik'
import * as Yup from 'yup'
import { Button, FormGroup } from 'semantic-ui-react'
import FormLayout from '@/components/ProForm/FormLayout'
import {
    ProFormDropdown,
    ProFormInput,
    ProFormTextArea,
} from '@/components/ProForm'
import { invoke } from '@tauri-apps/api/core'
import { Spinner, InitialForm } from '@/app/xbox/components'
import { InvokeResponse } from '@/global'
import { toast, ToastContainer } from 'react-toastify'
import { storeOptions } from '@/app/xbox/constants'
import { Layout } from 'antd'

const { Content } = Layout

const SignupSchema = Yup.object().shape({
    xToken: Yup.string()
        .matches(
            /^XBL3\.0/,
            'xToken格式必须为XBL 3.0开头， 非微软购物车。先进入阿根廷游戏页面，再进入购物车获取！',
        )
        .required('必填'),
    muid: Yup.string().required('必填'),
    store: Yup.string().required('必填'),
    productName: Yup.string().required('必填'),
})

export type FormValue = {
    xToken: string
    muid: string
    store: string
    productName: string
}

const initialValues = {
    muid: '',
    xToken: '',
    productName: '',
    store: 'NG',
}

const XboxHome = () => {
    const [loading, setLoading] = useState<boolean>(false)

    const handleSubmit: FormikConfig<FormValue>['onSubmit'] = async (
        { xToken, ...values },
        actions,
    ) => {
        actions.setSubmitting(true)
        console.log('xToken', xToken)
        try {
            await invoke('get_add_good_cart', {
                params: {
                    xToken: xToken.trim(),
                    ...values,
                },
            })
            toast.success('🦄 加入购物车成功!', {
                position: 'top-center',
                autoClose: 1000,
            })
        } catch (e: unknown) {
            toast.error((e as InvokeResponse<null>)?.message, {
                position: 'top-center',
                autoClose: 1000,
            })
        } finally {
            actions.setSubmitting(false)
        }
    }

    useEffect(() => {
        toast.success('🦄 加入购物车成功!', {
            position: 'top-center',
            autoClose: 1000,
        })
    }, [])

    return (
        <Layout style={{ height: '100%' }}>
            <Content>
                <ToastContainer />

                <FormLayout className="p-4" loading={loading}>
                    <Formik<FormValue>
                        initialValues={initialValues}
                        validationSchema={SignupSchema}
                        onSubmit={handleSubmit}
                    >
                        {(formikProps) => {
                            return (
                                <Form>
                                    <Spinner
                                        loading={
                                            formikProps.isSubmitting || loading
                                        }
                                    >
                                        <div
                                            className="p-4 rounded mb-4"
                                            style={{ background: '#EAEBEC' }}
                                        >
                                            <FormGroup widths="equal">
                                                <Field
                                                    name="muid"
                                                    label="x_authorization_muid"
                                                    placeholder="是x_authorization_muid！！！"
                                                    component={ProFormInput}
                                                />
                                                <Field
                                                    name="productName"
                                                    label={
                                                        <span>
                                                            <span
                                                                style={{
                                                                    marginInlineEnd:
                                                                        '1rem',
                                                                }}
                                                            >
                                                                商品id
                                                            </span>
                                                        </span>
                                                    }
                                                    placeholder="productName"
                                                    // selection
                                                    fluid
                                                    component={ProFormInput}
                                                />

                                                <Field
                                                    name="store"
                                                    as="select"
                                                    label="商店区域"
                                                    options={storeOptions}
                                                    selection
                                                    fluid
                                                    component={ProFormDropdown}
                                                />
                                            </FormGroup>
                                            <Field
                                                name="xToken"
                                                label="xToken"
                                                rows={3}
                                                placeholder="类似 XBL 3.0 xxxx"
                                                component={ProFormTextArea}
                                            />
                                        </div>
                                        <Button
                                            type="reset"
                                            disabled={formikProps.isSubmitting}
                                            primary
                                            color="brown"
                                            onClick={() => {
                                                formikProps.setValues(
                                                    {
                                                        muid: '',
                                                        xToken: '',
                                                        productName: '',
                                                        store: 'NG',
                                                    },
                                                    true,
                                                )
                                            }}
                                        >
                                            重置
                                        </Button>
                                        <Button
                                            type="submit"
                                            disabled={formikProps.isSubmitting}
                                            primary
                                            color="google plus"
                                        >
                                            加入购物车
                                        </Button>
                                        <InitialForm
                                            defaultValues={initialValues}
                                            values={formikProps.values}
                                        />
                                    </Spinner>
                                </Form>
                            )
                        }}
                    </Formik>
                </FormLayout>
            </Content>
        </Layout>
    )
}

export default XboxHome
