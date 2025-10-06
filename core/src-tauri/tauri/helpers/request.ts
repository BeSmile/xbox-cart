import axios, { AxiosRequestConfig } from 'axios';
import { number } from 'prop-types';

const instance = axios.create({
  baseURL: 'http://localhost:8000/api-xbox',
  timeout: 1000,
  headers: {'X-Custom-Header': 'foobar'}
});

export const GET = (url: string, config?: AxiosRequestConfig) => {
  
  return instance.get(url, config)
};

export default instance;