import React from 'react';
import clsx from 'clsx';
import {useLocation} from '@docusaurus/router';
import {LANGUAGES} from '../languages';
import {setLang, useLang} from '../langStore';
import styles from './LangPicker.module.css';

/** The navbar switch; only on the developer pages, the only ones the language changes. */
export default function LangPicker() {
  const lang = useLang();
  const {pathname} = useLocation();
  if (!pathname.startsWith('/developer')) return null;
  return (
    <div className={styles.picker} role="group" aria-label="Programming language">
      {LANGUAGES.map((l) => (
        <button
          key={l.id}
          type="button"
          className={clsx(styles.option, lang === l.id && styles.active)}
          aria-pressed={lang === l.id}
          title={l.blurb}
          onClick={() => setLang(lang === l.id ? 'all' : l.id)}>
          {l.label}
        </button>
      ))}
    </div>
  );
}
