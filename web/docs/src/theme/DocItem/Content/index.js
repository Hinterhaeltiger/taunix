import React from 'react';
import Content from '@theme-original/DocItem/Content';
import {useDoc} from '@docusaurus/plugin-content-docs/client';
import LangNotice from '@site/src/components/LangNotice';

export default function ContentWrapper(props) {
  const {frontMatter} = useDoc();
  return (
    <>
      <LangNotice langs={frontMatter.langs} />
      <Content {...props} />
    </>
  );
}
