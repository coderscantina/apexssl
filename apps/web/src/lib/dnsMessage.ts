import type { DnsRecord } from '@/generated'
import { useI18n } from '@/plugins/i18n'

import { recordAction, relativeName } from './domains'

const { t } = useI18n()

/** The open records as a message for whoever manages the DNS, one numbered line per record. */
export function dnsMessage(domain: string, records: DnsRecord[]): string {
  const lines = records.map((record, index) => {
    const values = {
      type: record.type,
      name: relativeName(record, domain),
      value: record.expected.join(' '),
      found: record.found.join(', '),
    }
    const action = recordAction(record)
    const line = action === 'change' ? t('domain.message.change', values) : action === 'remove' ? t('domain.message.remove', values) : t('domain.message.add', values)
    return `${index + 1}. ${line}`
  })
  return [t('domain.message.intro', { domain }), '', ...lines, '', t('domain.message.thanks')].join('\n')
}
