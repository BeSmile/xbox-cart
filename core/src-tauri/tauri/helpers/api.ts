import { GET } from '@/helpers/request';

export const fakeXboxStatus = () => {
  return GET('/status');
}