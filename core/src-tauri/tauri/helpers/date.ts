import * as dayjs from 'dayjs'
import utc from 'dayjs/plugin/utc'
import timezone from 'dayjs/plugin/timezone'
// const utc = require('@dayjs/plugin-utc');
// const timezone = require('@dayjs/plugin-timezone');

dayjs.extend(utc)
dayjs.extend(timezone)

export default dayjs

export const getUTC8 = (date: string, format?: string) => {
  return dayjs
    .utc(date)
    .tz('Asia/Shanghai')
    .add(8, 'hours')
    .format(format ?? 'YYYY-MM-DD HH:mm')
}
