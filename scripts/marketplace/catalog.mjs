// Run with Node 22+ from any directory to refresh the published inventory.
import { writeFile, rename, mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

export async function readMarketplace() {
  const endpoint = 'https://firestore.googleapis.com/v1/projects/flutterflow-io-6f20/databases/(default)/documents';
  const query = { from: [{ collectionId: 'marketplace_items' }], where: {
    fieldFilter: { field: { fieldPath: 'status' }, op: 'EQUAL', value: { stringValue: 'PUBLISHED' } }
  }};
  async function post(operation, body) {
    const r = await fetch(endpoint + ':' + operation, {method:'POST',
      headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
    if (!r.ok) throw Error(operation + ' HTTP ' + r.status);
    return r.json();
  }
  const [count] = await post('runAggregationQuery', {structuredAggregationQuery:{
    structuredQuery:query, aggregations:[{alias:'total',count:{}}]}});
  const expected = Number(count.result.aggregateFields.total.integerValue);
  const fetchedAt = count.readTime;
  const fields = ('name status type category price_cents description full_description documentation_url ' +
    'cover_image_url gallery_image_urls screenshot_urls keywords tags flutterflow_features supported_platforms ' +
    'third_party_services usage_instructions version last_updated run_mode_url num_times_added ratings ' +
    'content_storage_path objects template_type is_storing_project_proto sample_app_type').split(' ');
  function decode(v) {
    if (v.arrayValue) return (v.arrayValue.values || []).map(decode);
    if (v.mapValue) return Object.fromEntries(Object.entries(v.mapValue.fields || {}).map(([k,v])=>[k,decode(v)]));
    if ('integerValue' in v) return Number(v.integerValue);
    return Object.values(v)[0];
  }
  const orderBy = [{field:{fieldPath:'__name__'},direction:'ASCENDING'}];
  const items = [], sources = [];
  let startAt;
  while (true) {
    const page = await post('runQuery', {readTime:fetchedAt,structuredQuery:{...query,
      select:{fields:fields.map(fieldPath=>({fieldPath}))},orderBy,startAt,limit:100}});
    const docs = page.map(x=>x.document).filter(Boolean);
    for (const doc of docs) {
      const h = Object.fromEntries(Object.entries(doc.fields).map(([k,v])=>[k,decode(v)]));
      const id = doc.name.split('/').pop();
      const path = h.content_storage_path;
      delete h.content_storage_path;
      items.push({...h,objectID:id});
      if ((h.price_cents === 0 || h.price_cents == null) && path) {
        const cover = new URL(h.cover_image_url);
        if (cover.hostname !== 'firebasestorage.googleapis.com' || !path.startsWith('marketplace/items/'+id+'/')) {
          throw Error('Unexpected published storage path for ' + id);
        }
        cover.pathname = cover.pathname.split('/o/')[0] + '/o/' + encodeURIComponent(path);
        cover.search = '?alt=media';
        sources.push({id,name:h.name,type:h.type,priceBasis:h.price_cents == null?'omitted':'zero',
          objects:h.objects,templateType:h.template_type,projectProto:h.is_storing_project_proto,source:cover.href});
      }
    }
    if (docs.length < 100) break;
    startAt = {values:[{referenceValue:docs.at(-1).name}],before:false};
  }
  if (new Set(items.map(x=>x.objectID)).size !== expected || items.length !== expected) {
    throw Error('Incomplete snapshot: ' + items.length + ' / ' + expected);
  }
  return {catalog:{fetchedAt,source:'https://marketplace.flutterflow.io/',expected,items},sources};
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = new URL('../../marketplace-local/', import.meta.url);
  const {catalog,sources} = await readMarketplace();
  await mkdir(root,{recursive:true});
  for (const [name,value] of [['catalog.json',catalog],['free-sources.json',sources]]) {
    const dest = new URL(name,root), tmp = new URL(name+'.'+process.pid+'.tmp',root);
    await writeFile(tmp,JSON.stringify(value));
    await rename(tmp,dest);
  }
  console.log(catalog.items.length,'listings,',sources.length,'template sources');
}
