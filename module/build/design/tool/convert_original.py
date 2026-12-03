#!/usr/bin/env python3
"""Turn the MediConnect project read from the original (data/screen/*.json = each frame's
DslDocument from frame.implementation, data/mediconnect.json = theme + component trees from
component.node_query) into this rebuild's design format (data/mediconnect_design.json).

Standard components (std.*) are rebuilt from their template trees plus the sizes and colours
measured on the original's own component captures (shots/original/components/*.png, 1:1).
Run: python3 tool/convert_original.py  (from app/)
"""
import json, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, '..', '..', 'src', 'design', 'data')
SRC = json.load(open(os.path.join(DATA, 'mediconnect.json')))
THEME = SRC['theme']
SPACING = THEME['spacing']          # xs 2, sm 4, md 8, lg 12, xl 16, xxl 48, xxxl 64
RADII = THEME['radii']
FRAME_ORDER = ['frame1', 'frame5', 'frame7', 'frame4', 'frame3', 'frame6', 'frame2']

_next = [1000]
def nid():
    _next[0] += 1
    return _next[0]

# ------------------------------------------------------------------ value readers
# Frames use the DSL encoding ({"color": {"color": "x"}}), component trees use
# property_value records ({"kind": "property_value", "value_kind": "color", "value": "x"}).

def pv(v):
    return isinstance(v, dict) and v.get('kind') == 'property_value'

def slot_of(v):
    if pv(v) and v.get('value_kind') == 'slot_binding':
        return v['name']
    if isinstance(v, str) and v.startswith('$') and len(v) > 1:
        return v[1:]
    return None

def tok_space(t):
    if isinstance(t, (int, float)):
        return float(t)
    if isinstance(t, str):
        if t in SPACING:
            return float(SPACING[t])
        try:
            return float(t)
        except ValueError:
            return 0.0
    return 0.0

def color(v):
    """colour token, '#hex' or 'token/NN' (NN = opacity percent)."""
    if v is None:
        return None
    if isinstance(v, str):
        if v.startswith('ComparisonConditionalValue'):
            return None
        return v
    if pv(v):
        if v.get('value_kind') == 'color':
            c = v['value']
            op = v.get('opacity_percent') or v.get('opacityPercent')
            return f"{c}/{int(op)}" if op not in (None, 100) else c
        return None
    if isinstance(v, dict) and 'color' in v:
        inner = v['color']
        if isinstance(inner, dict):
            c = inner.get('color')
            op = inner.get('opacityPercent')
            return f"{c}/{int(op)}" if op not in (None, 100) else c
        return inner
    return None

def edges(v):
    """[left, top, right, bottom]"""
    if v is None:
        return None
    if pv(v):
        if v.get('value_kind') == 'padding_token':
            t = tok_space(v['token']); return [t, t, t, t]
        if v.get('value_kind') == 'padding':
            return [v['left'], v['top'], v['right'], v['bottom']]
        return None
    if isinstance(v, dict) and 'edgeInsets' in v:
        e = v['edgeInsets']
        if 'token' in e:
            t = tok_space(e['token']); return [t, t, t, t]
        out = []
        for side in ('left', 'top', 'right', 'bottom'):
            tk = e.get(side + 'Token')
            out.append(tok_space(tk) if tk is not None else float(e.get(side, 0)))
        return out
    if isinstance(v, (int, float)):
        return [float(v)] * 4
    if isinstance(v, str):
        t = tok_space(v); return [t, t, t, t]
    return None

def radius(v):
    if v is None:
        return None
    if pv(v):
        if v.get('value_kind') == 'radius':
            r = v['value']; return float(max(r.get('top_left', 0), r.get('top_right', 0), r.get('bottom_left', 0), r.get('bottom_right', 0)))
        if v.get('value_kind') == 'radius_token':
            return float(RADII.get(v.get('token'), 0))
        return None
    if isinstance(v, dict) and 'radius' in v:
        r = v['radius']; return float(max(r.get('topLeft', 0), r.get('topRight', 0), r.get('bottomLeft', 0), r.get('bottomRight', 0)))
    if isinstance(v, dict) and 'radiusToken' in v:
        return float(RADII.get(v['radiusToken'], 0))
    if isinstance(v, (int, float)):
        return float(v)
    if isinstance(v, str) and v in RADII:
        return float(RADII[v])
    return None

SIDE_BITS = {'left': 1, 'top': 2, 'right': 4, 'bottom': 8}

def border(v):
    """(width, colour, sides bitmask (0 = all))"""
    if v is None:
        return None
    if isinstance(v, str):
        m = re.match(r'BorderSidedValue\((\w+),\s*([\d.]+),\s*([^)]+)\)', v)
        if m:
            return float(m.group(2)), m.group(3).strip(), SIDE_BITS.get(m.group(1), 0)
        m = re.match(r'BorderSlotValue\(([\d.]+),\s*\$(\w+)\)', v)
        if m:
            return float(m.group(1)), 'primary', 0
        return None
    if pv(v) and v.get('value_kind') == 'border':
        b = v['value']; return float(b.get('width', 1)), b.get('color', 'outline'), 0
    if isinstance(v, dict) and 'border' in v:
        b = v['border']; return float(b.get('width', 1)), b.get('color', 'outline'), 0
    if isinstance(v, dict) and 'borderSided' in v:
        b = v['borderSided']; return float(b.get('width', 1)), b.get('color', 'outline'), SIDE_BITS.get(b.get('side'), 0)
    return None

def named(v):
    if v is None:
        return None
    if pv(v) and v.get('value_kind') == 'align_named':
        return v['name']
    if isinstance(v, dict) and 'align' in v:
        return v['align'].get('named')
    if isinstance(v, str):
        return v
    return None

def length(v):
    """('fixed', px) | ('fill',) | ('token', px) | None"""
    if v is None:
        return None
    if pv(v):
        if v.get('value_kind') == 'px':
            return ('fixed', float(v['value']))
        if v.get('value_kind') == 'percent':
            return ('fill',) if float(v['value']) >= 99 else ('fixed', None)
        return None
    if isinstance(v, dict) and 'px' in v:
        p = v['px']
        return ('fill',) if p.get('isInfinity') else ('fixed', float(p['value']))
    if isinstance(v, dict) and 'percent' in v:
        return ('fill',)
    if isinstance(v, (int, float)):
        return ('fixed', float(v))
    if isinstance(v, str):
        if v.endswith('%'):
            return ('fill',)
        return ('fixed', tok_space(v))
    return None

def style(v):
    if v is None:
        return None
    if pv(v) and v.get('value_kind') == 'text_style':
        return v['value'].get('style')
    if isinstance(v, dict) and 'textStyle' in v:
        return v['textStyle'].get('styleName')
    if isinstance(v, str):
        return v
    return None

def icon_name(v):
    if v is None:
        return None
    if pv(v) and v.get('value_kind') == 'icon':
        return v['name']
    if isinstance(v, dict) and 'icon' in v:
        return v['icon'].get('name')
    if isinstance(v, str):
        return v
    return None

def text_of(v):
    if v is None:
        return ''
    if pv(v) and v.get('value_kind') == 'interpolated_string':
        return ''.join(x.get('value', '') if x.get('kind') == 'literal' else '{' + x['name'] + '}' for x in v['value'])
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)

def weight(v):
    if v is None:
        return 0.0
    if isinstance(v, str):
        return {'bold': 700.0, 'normal': 400.0, 'w500': 500.0, 'w600': 600.0}.get(v, 0.0)
    return float(v)

def is_expanded(p):
    e = p.get('expanded')
    if e is None:
        return False
    if pv(e):
        return bool(e.get('value', {}).get('enabled', True))
    if isinstance(e, dict) and 'expanded' in e:
        return bool(e['expanded'].get('enabled', True))
    return bool(e)

ALIGN_XY = {
    'top_left': (-1, -1), 'top_center': (0, -1), 'top_right': (1, -1),
    'center_left': (-1, 0), 'center': (0, 0), 'center_right': (1, 0),
    'bottom_left': (-1, 1), 'bottom_center': (0, 1), 'bottom_right': (1, 1),
    'start': (-1, -1), 'end': (1, 1),
}
MAIN = {'start': 'start', 'center': 'center', 'end': 'end', 'space_between': 'space_between',
        'space_around': 'space_around', 'space_evenly': 'space_evenly'}
CROSS = {'start': 'start', 'center': 'center', 'end': 'end', 'stretch': 'stretch'}

TITLE = {'column': 'Column', 'row': 'Row', 'container': 'Container', 'text': 'Text', 'icon': 'Icon',
         'iconbutton': 'Icon Button', 'scaffold': 'Scaffold', 'stack': 'Stack', 'wrap': 'Wrap',
         'grid': 'Grid', 'center': 'Center', 'chip': 'Chip', 'avatar': 'Avatar', 'badge': 'Badge',
         'divider': 'Divider', 'line_chart': 'Line Chart', 'sizedbox': 'Sized Box', 'spacer': 'Spacer',
         'switch': 'Switch', 'progress': 'Progress', 'input': 'Input'}

# ------------------------------------------------------------------ node building

def node(kind, name, **props):
    n = {'id': nid(), 'type': kind, 'name': name}
    n.update(props)
    n.setdefault('children', [])
    return n

class Ctx:
    def __init__(self, comp_ids, comp_meta, bindings=None):
        self.idmap = {}               # source node id -> converted node
        self.comp_ids = comp_ids      # key -> id
        self.comp_meta = comp_meta    # key -> dict(name, axes, params, wants_max, expanded)
        self.bindings = bindings      # list to collect (param, node_id, prop, mode) inside a component

def wants_max(n, ctx):
    """Does this node take all the width it is offered (Flutter's mainAxisSize.max etc.)?"""
    t = n['type']; p = n.get('properties') or {}
    w = length(p.get('width'))
    if w is not None:
        return w[0] == 'fill'
    if t == 'row':
        return p.get('main_size') != 'min'
    if t in ('divider', 'line_chart', 'grid', 'center', 'input'):
        return True
    if t.startswith('@'):
        key = t[1:]
        if key == 'std.button':
            return bool(p.get('full_width'))
        if key in ('std.textfield', 'std.accordion', 'std.bottom_nav', 'std.checkbox'):
            return True
        meta = ctx.comp_meta.get(key)
        return bool(meta and meta['wants_max'])
    if t in ('column', 'container', 'stack', 'scaffold', 'expanded'):
        if t == 'column' and named(p.get('cross_align')) == 'stretch':
            return True
        return any(wants_max(c, ctx) for c in n.get('children', []))
    return False

def apply_size(out, n, parent, ctx, expanded):
    """Width/height from the parent's layout rules (MECHANICS.md §4)."""
    p = n.get('properties') or {}
    w = length(p.get('width')); h = length(p.get('height'))
    pt = parent['type'] if parent else None
    pp = (parent.get('properties') or {}) if parent else {}
    width = height = 'hug'
    if pt in ('column', 'scaffold_body'):
        if expanded:
            height = 'fill'
        if wants_max(n, ctx) or named(pp.get('cross_align')) == 'stretch':
            width = 'fill'
    elif pt == 'row':
        if expanded:
            width = 'fill'
        if named(pp.get('cross_align')) == 'stretch':
            height = 'fill'
    elif pt in ('container', 'scaffold', 'center', 'stack', 'instance'):
        has_align = pp.get('align_child') is not None or pt == 'center'
        pw = length(pp.get('width')); ph = length(pp.get('height'))
        if pt == 'scaffold':
            width = height = 'fill'
        else:
            if (pw and pw[0] == 'fixed' and not has_align) or wants_max(n, ctx):
                width = 'fill'
            if ph and ph[0] == 'fixed' and not has_align:
                height = 'fill'
    elif pt in ('wrap',):
        pass
    elif pt == 'grid':
        width = height = 'fill'
    if w is not None:
        width = 'fill' if w[0] == 'fill' else (w[1] if w[1] is not None else 'fill')
    if h is not None:
        height = 'fill' if h[0] == 'fill' else h[1]
    out['width'] = width
    out['height'] = height

def bind(ctx, v, node_id, prop, mode='direct'):
    s = slot_of(v)
    if s and ctx.bindings is not None:
        ctx.bindings.append({'param': s, 'node': node_id, 'prop': prop, 'mode': mode, 'map': []})
        return True
    return False

def convert(n, parent, ctx, expanded=False):
    """DSL node -> list of rebuild nodes (remembers which rebuild node each source node became)."""
    res = _convert(n, parent, ctx, expanded)
    sid = n.get('id') or n.get('editorId')
    if sid and res and ctx.idmap is not None:
        main = res[0]
        if main['name'] == 'Margin' and main['children']:
            main = main['children'][0]
        if n['type'] == 'iconbutton' and main['children']:
            main = main['children'][0]
        ctx.idmap[sid] = main
    return res

def _convert(n, parent, ctx, expanded=False):
    t = n['type']; p = n.get('properties') or {}
    kids = n.get('children', [])
    if t == 'expanded':
        # the wrapper only makes its child take the remaining main-axis space
        out = []
        for c in kids:
            out += convert(c, parent, ctx, expanded=True)
        return out
    expanded = expanded or is_expanded(p)
    if t.startswith('@'):
        return [instance(n, parent, ctx, expanded)]
    if t == '$child':
        return [node('Container', '$slot', width='fill', height='hug')]
    name = TITLE.get(t, t.title())
    out = {}
    if p.get('visible') is False:
        out['visible'] = False
    pad = edges(p.get('padding'))
    if pad:
        out['padding'] = pad
    bg = color(p.get('bg'))
    if bg:
        out['fill'] = bg
    r = radius(p.get('radius'))
    if r is not None:
        out['radius'] = r
    b = border(p.get('border'))
    if b:
        out['border_width'], out['border_color'], out['border_sides'] = b
    if t == 'scaffold':
        res = node('Container', 'Scaffold', fill=bg or 'background', width='fill', height='fill',
                   align_x=-1.0, align_y=-1.0)
        for c in kids:
            res['children'] += convert(c, {'type': 'scaffold', 'properties': p}, ctx)
        return [res]
    if t in ('column', 'row'):
        kind = 'Column' if t == 'column' else 'Row'
        gap = p.get('spacing')
        if gap is not None:
            out['gap'] = tok_space(gap)
        ma = named(p.get('main_align')) or named(p.get('align'))
        if ma in MAIN:
            out['main_align'] = MAIN[ma]
        ca = named(p.get('cross_align')) or named(p.get('align_child'))
        if ca in CROSS:
            out['cross_align'] = CROSS[ca]
        elif t == 'row':
            # rows centre their children across by default (the patient header's avatar sits
            # centred beside the grid in the original's capture); columns start-align
            out['cross_align'] = 'center'
        res = node(kind, name, **out)
        apply_size(res, n, parent, ctx, expanded)
        if parent is not None and parent['type'] == 'scaffold' and t == 'column':
            res['width'] = 'fill'; res['height'] = 'fill'
        children = []
        for c in kids:
            children += convert(c, n, ctx)
        if p.get('divider') and len(children) > 1:
            joined = []
            for i, c in enumerate(children):
                if i:
                    joined.append(node('Divider', '$divider', width='fill', height=1.0, fill='divider'))
                joined.append(c)
            children = joined
        res['children'] = children
        return [res]
    if t in ('container', 'center', 'stack'):
        kind = 'Stack' if t == 'stack' else 'Container'
        al = named(p.get('align_child')) or (named(p.get('align')) if t == 'stack' else None)
        if t == 'center':
            al = 'center'
        ax, ay = ALIGN_XY.get(al or 'top_left', (-1, -1))
        out['align_x'] = float(ax); out['align_y'] = float(ay)
        res = node(kind, name, **out)
        apply_size(res, n, parent, ctx, expanded)
        if t == 'center':
            res['width'] = 'fill'
        for c in kids:
            res['children'] += convert(c, {'type': t, 'properties': p}, ctx)
        margin = edges(p.get('margin'))
        if margin and any(margin):
            wrap = node('Container', 'Margin', padding=margin, align_x=-1.0, align_y=-1.0,
                        width=res['width'], height=res['height'])
            res['width'] = 'fill' if res['width'] == 'fill' else res['width']
            wrap['children'] = [res]
            return [wrap]
        return [res]
    if t in ('wrap', 'grid'):
        out['gap'] = tok_space(p.get('spacing', 0))
        if t == 'grid':
            out['columns'] = int(p.get('columns', 2))
        res = node('Wrap', name, **out)
        apply_size(res, n, parent, ctx, expanded)
        if t == 'grid':
            res['width'] = 'fill'
        for c in kids:
            res['children'] += convert(c, n, ctx)
        return [res]
    if t == 'text':
        out['text'] = text_of(p.get('content'))
        st = style(p.get('style'))
        if st:
            out['text_style'] = st
        c = color(p.get('color'))
        out['color'] = c or 'primary_text'
        wv = weight(p.get('font_weight'))
        if wv:
            out['weight'] = wv
        if p.get('font_size'):
            out['font_size'] = float(p['font_size'])
        if p.get('line_height'):
            out['line_height'] = float(p['line_height'])
        if p.get('max_lines'):
            out['max_lines'] = int(p['max_lines'])
        if p.get('decoration') == 'underline':
            out['underline'] = True
        res = node('Text', name, **out)
        apply_size(res, n, parent, ctx, expanded)
        bind(ctx, p.get('content'), res['id'], 'text')
        bind(ctx, p.get('color'), res['id'], 'color')
        if isinstance(p.get('visible'), str):
            res['visible'] = True
        return [res]
    if t == 'icon':
        nm = icon_name(p.get('name')) or 'star'
        res = node('Icon', name, icon=nm if not slot_of(p.get('name')) else '',
                   font_size=float(p.get('size', 24) or 24), color=color(p.get('color')) or 'primary_text')
        if p.get('visible') is False:
            res['visible'] = False
        if isinstance(p.get('visible'), str):
            res['visible'] = True
            if ctx.bindings is not None and p.get('visible') == 'Show Arrow':
                pass
        apply_size(res, n, parent, ctx, expanded)
        res['width'] = 'hug'; res['height'] = 'hug'
        bind(ctx, p.get('name'), res['id'], 'icon')
        bind(ctx, p.get('color'), res['id'], 'color')
        return [res]
    if t == 'iconbutton':
        size = float(p.get('size', 24) or 24)
        ic = node('Icon', 'Icon', icon=icon_name(p.get('name')) or 'star', font_size=size,
                  color=color(p.get('color')) or 'primary_text')
        bind(ctx, p.get('name'), ic['id'], 'icon')
        out['padding'] = [8.0, 8.0, 8.0, 8.0]
        out['align_x'] = 0.0; out['align_y'] = 0.0
        res = node('Container', name, **out)
        res['width'] = 'hug'; res['height'] = 'hug'
        res['children'] = [ic]
        return [res]
    if t == 'avatar':
        size = float(p.get('size', 40) or 40)
        res = node('Avatar', name, text=text_of(p.get('text')), font_size=size,
                   fill=color(p.get('bg')) or 'primary_container', color=color(p.get('color')) or 'on_primary_container',
                   radius=9999.0)  # drawn round whatever its radius says (capture of Dossier Patient)
        return [res]
    if t == 'badge':
        size = float(p.get('size', 12) or 12)
        res = node('Badge', name, text=text_of(p.get('content')), fill=color(p.get('color')) or 'error',
                   color=color(p.get('text_color')) or 'on_error', font_size=size, radius=9999.0,
                   padding=[6.0, 1.0, 6.0, 1.0], text_style='label_small', weight=600.0)
        return [res]
    if t == 'chip':
        out.setdefault('fill', 'secondary_background')
        out['text'] = text_of(p.get('content'))
        out['color'] = color(p.get('color')) or 'primary_text'
        out['padding'] = [8.0, 4.0, 8.0, 4.0]
        out['text_style'] = 'label_medium'
        res = node('Chip', name, **out)
        return [res]
    if t == 'divider':
        th = float(p.get('thickness', 1) or 1)
        res = node('Divider', name, fill=color(p.get('color')) or 'divider', border_width=th, width='fill', height=16.0)
        return [res]
    if t == 'line_chart':
        vals = [float(x) for x in str(p.get('data', '')).split(',') if x.strip()]
        res = node('LineChart', name, values=vals, text=str(p.get('labels', '')),
                   color=color(p.get('color')) or 'primary', curved=bool(p.get('curved', True)),
                   checked=bool(p.get('show_dots', False)), border_width=float(p.get('line_width', 2)))
        apply_size(res, n, parent, ctx, expanded)
        res['width'] = 'fill'
        if res['height'] == 'hug':
            res['height'] = 160.0
        return [res]
    if t == 'sizedbox':
        hh = length(p.get('height')); ww = length(p.get('width'))
        res = node('Spacer', name, width=(ww[1] if ww and ww[0] == 'fixed' else 0.0),
                   height=(hh[1] if hh and hh[0] == 'fixed' else 0.0))
        return [res]
    if t == 'spacer':
        horiz = parent is not None and parent['type'] == 'row'
        res = node('Spacer', name, width='fill' if horiz else 0.0, height=0.0 if horiz else 'fill')
        return [res]
    if t == 'switch':
        return [node('Switch', name, checked=bool(p.get('value', False)))]
    if t == 'input':
        res = node('Text', 'Input', text=text_of(p.get('hint')), color='hint', text_style='body_large', width='fill')
        bind(ctx, p.get('hint'), res['id'], 'text')
        return [res]
    if t == 'progress':
        return [node('Progress', name, visible=False)]
    res = node('Container', name, **out)
    return [res]

# ------------------------------------------------------------------ instances

def axis_choice(meta, props):
    choice = []
    for ax in meta['axes']:
        key = ax['key']
        v = props.get(key)
        if v is None:
            choice.append(ax['default'])
            continue
        sv = str(v).lower() if isinstance(v, bool) else str(v)
        if sv in ax['options']:
            choice.append(ax['options'].index(sv))
        else:
            choice.append(ax['default'])
    return choice

def param_value(v):
    if isinstance(v, bool):
        return 'true' if v else 'false'
    if isinstance(v, dict):
        if 'icon' in v or (pv(v) and v.get('value_kind') == 'icon'):
            return icon_name(v) or ''
        return color(v) or ''
    return text_of(v)

def instance(n, parent, ctx, expanded):
    key = n['type'][1:]
    p = n.get('properties') or {}
    meta = ctx.comp_meta[key]
    params = []
    for k, v in p.items():
        if k in meta['param_names']:
            params.append([k, param_value(v)])
    res = node('Component', meta['name'], component=ctx.comp_ids[key], params=params,
               variant=axis_choice(meta, p))
    apply_size(res, n, parent, ctx, expanded or meta.get('expanded', False))
    if meta.get('expanded') and parent is not None and parent['type'] == 'row':
        res['width'] = 'fill'
    slot_parent = {'type': 'row', 'properties': {}} if key == 'std.bottom_nav' else \
        {'type': 'column', 'properties': {'cross_align': {'align': {'named': 'stretch'}}}}
    for c in n.get('children', []):
        res['children'] += convert(c, slot_parent, ctx)
    return res

# ------------------------------------------------------------------ components from trees

def tree_from_list(nodes):
    by = {x['id']: dict(x, children=[]) for x in nodes}
    root = None
    for x in nodes:
        if x.get('parent_id') and x['parent_id'] in by:
            by[x['parent_id']]['children'].append(by[x['id']])
        else:
            root = root or by[x['id']]
    return root

def custom_component(key, c, ctx, cid):
    root_dsl = tree_from_list(c['nodes'])
    bindings = []
    sub = Ctx(ctx.comp_ids, ctx.comp_meta, bindings)
    root = convert(root_dsl, {'type': 'instance', 'properties': {}}, sub)[0]
    # the root fills the instance's box unless it has a size of its own (a date pill is 54 wide)
    rp = root_dsl.get('properties') or {}
    rw, rh = length(rp.get('width')), length(rp.get('height'))
    if not (rw and rw[0] == 'fixed'):
        root['width'] = 'fill'
    if not (rh and rh[0] == 'fixed'):
        root['height'] = 'fill'
    idmap = sub.idmap
    params = []
    for pr in c.get('props') or []:
        default = pr.get('default')
        if isinstance(default, dict):
            default = icon_name(default) or color(default) or ''
        params.append({'name': pr['name'], 'preview': text_of(default)})
        for b in pr.get('bindings') or []:
            target = idmap.get(b['node'])
            if not target:
                continue
            prop = {'content': 'text', 'name': 'icon', 'color': 'color', 'bg': 'fill', 'visible': 'visible'}.get(b['property'], b['property'])
            mode = 'visible_when_present' if b.get('mode') == 'visibility_when_present' else 'direct'
            if prop == 'visible' and pr.get('type') == 'string' and b.get('mode') == 'direct':
                mode = 'visible_when_present'
            bindings.append({'param': pr['name'], 'node': target['id'], 'prop': prop, 'mode': mode, 'map': []})
    axes = [{'name': v.get('label') or v['key'], 'key': v['key'], 'options': v['options'],
             'default': v['options'].index(v.get('default_option')) if v.get('default_option') in v['options'] else 0,
             'toggle': v.get('kind') == 'bool'} for v in c.get('variants') or []]
    overrides = []
    def ov(axis_key, option, target, **patch):
        ai = [a['key'] for a in axes].index(axis_key)
        oi = axes[ai]['options'].index(option)
        overrides.append({'axis': ai, 'option': oi, 'node': target['id'], 'patch': patch})
    # variant looks measured on the original's captures (shots/original/components)
    if key in ('med_item', 'appointment_card'):
        ov('urgent', 'true', idmap['container2'], fill='error')
    if key == 'date_pill':
        ov('active', 'true', idmap['container4'], fill='primary', border_color='primary')
        ov('active', 'true', idmap['text5'], color='on_primary')
        ov('active', 'true', idmap['text6'], color='on_primary')
    if key == 'date_pill':
        # the tree read back lost this padding's per-side tokens (all 0); the original's capture
        # of the pill (shots/original/components/20_date_pill_1.png) shows 8 px all round and
        # left-aligned texts
        idmap['container4']['padding'] = [8.0, 8.0, 8.0, 8.0]
        idmap['column2']['cross_align'] = 'start'
    if key == 'appointment_card__bc2cbd88':
        # text4 colour: "status == Urgent ? error : success"
        bindings.append({'param': 'status', 'node': idmap['text4']['id'], 'prop': 'color', 'mode': 'map',
                         'map': [['Urgent', 'error'], ['*', 'success']]})
    if key == 'settings_item':
        ov('value', 'empty', idmap['text3'], visible=False)
    root_p = root_dsl.get('properties') or {}
    return {'id': cid, 'name': c['display_name'], 'root': root, 'params': params,
            'axes': [{k: a[k] for k in ('name', 'options', 'default', 'toggle')} for a in axes],
            'overrides': overrides, 'bindings': bindings, 'key': key}

# ------------------------------------------------------------------ standard components
# Sizes from the captures (1:1): button medium 78x22 / small 72x19 / large full 408x32,
# text field box 34 high with a 12 px label 6 px above, nav item 24 px icon + 10 px label,
# switch track 52x32, checkbox 20x20, accordion rows 53 high with 16 px padding.

def std_button(cid):
    icon = node('Icon', 'Icon', icon='', font_size=16.0, color='on_primary', visible=False)
    text = node('Text', 'Text', text='Button', text_style='label_medium', color='on_primary', weight=600.0)
    icon_end = node('Icon', 'Icon', icon='', font_size=16.0, color='on_primary', visible=False)
    row = node('Row', 'Row', gap=8.0, cross_align='center', width='hug', children=[icon, text, icon_end])
    root = node('Container', 'Container', fill='primary', radius=2.0, padding=[20.0, 4.0, 20.0, 4.0],
                align_x=0.0, align_y=0.0, width='fill', height='fill', children=[row])
    axes = [
        {'name': 'Variant', 'options': ['primary', 'secondary', 'outline', 'ghost', 'destructive'], 'default': 0, 'toggle': False},
        {'name': 'Size', 'options': ['small', 'medium', 'large'], 'default': 1, 'toggle': False},
        {'name': 'Full Width', 'options': ['false', 'true'], 'default': 0, 'toggle': True},
        {'name': 'Loading', 'options': ['false', 'true'], 'default': 0, 'toggle': True},
        {'name': 'Disabled', 'options': ['false', 'true'], 'default': 0, 'toggle': True},
    ]
    o = []
    def ov(a, opt, target, **patch):
        o.append({'axis': a, 'option': opt, 'node': target['id'], 'patch': patch})
    ov(0, 1, root, fill='secondary'); ov(0, 1, text, color='on_secondary')
    ov(0, 1, icon, color='on_secondary'); ov(0, 1, icon_end, color='on_secondary')
    ov(0, 2, root, fill='', border_width=1.0, border_color='outline')
    for t in (text, icon, icon_end):
        ov(0, 2, t, color='primary_text'); ov(0, 3, t, color='primary_text')
    ov(0, 3, root, fill='', padding=[0.0, 4.0, 0.0, 4.0])
    ov(0, 4, root, fill='error')
    for t in (text, icon, icon_end):
        ov(0, 4, t, color='on_error')
    ov(1, 0, root, padding=[16.0, 2.5, 16.0, 2.5])
    ov(1, 2, root, padding=[24.0, 9.0, 24.0, 9.0], radius=4.0)
    ov(4, 1, root, opacity=0.5)
    bindings = [
        {'param': 'content', 'node': text['id'], 'prop': 'text', 'mode': 'direct', 'map': []},
        {'param': 'icon', 'node': icon['id'], 'prop': 'icon', 'mode': 'direct', 'map': []},
        {'param': 'icon', 'node': icon['id'], 'prop': 'visible', 'mode': 'visible_when_present', 'map': []},
        {'param': 'icon_end', 'node': icon_end['id'], 'prop': 'icon', 'mode': 'direct', 'map': []},
        {'param': 'icon_end', 'node': icon_end['id'], 'prop': 'visible', 'mode': 'visible_when_present', 'map': []},
    ]
    params = [{'name': 'content', 'preview': 'Button'}, {'name': 'icon', 'preview': ''}, {'name': 'icon_end', 'preview': ''}]
    return {'id': cid, 'name': 'Button', 'root': root, 'params': params, 'axes': axes, 'overrides': o,
            'bindings': bindings, 'key': 'std.button', 'full_width_axis': 2}

def std_textfield(cid):
    label = node('Text', 'Text', text='', text_style='label_medium', color='primary_text', weight=600.0, visible=False)
    lead = node('Icon', 'Icon', icon='', font_size=16.0, color='primary_text', visible=False)
    hint = node('Text', 'Input', text='Type here...', text_style='body_large', color='hint', width='fill')
    trail = node('Icon', 'Icon', icon='', font_size=16.0, color='secondary_text', visible=False)
    row = node('Row', 'Row', gap=8.0, cross_align='center', width='fill', children=[lead, hint, trail])
    box = node('Container', 'Container', border_width=1.0, border_color='outline', padding=[4.0, 6.0, 8.0, 6.0],
               width='fill', height=34.0, align_x=-1.0, align_y=0.0, children=[row])
    helper = node('Text', 'Text', text='', text_style='body_small', color='secondary_text', visible=False)
    root = node('Column', 'Column', gap=6.0, cross_align='stretch', width='fill', height='fill',
                children=[label, box, helper])
    axes = [{'name': 'Variant', 'options': ['outlined', 'filled', 'ghost'], 'default': 0, 'toggle': False},
            {'name': 'Error', 'options': ['false', 'true'], 'default': 0, 'toggle': True}]
    o = [{'axis': 0, 'option': 1, 'node': box['id'], 'patch': {'fill': 'secondary_background', 'border_width': 0.0}},
         {'axis': 0, 'option': 2, 'node': box['id'], 'patch': {'border_width': 0.0, 'padding': [0.0, 0.0, 0.0, 0.0], 'height': 'hug'}},
         {'axis': 1, 'option': 1, 'node': box['id'], 'patch': {'border_color': 'error'}}]
    b = lambda prm, nd, pr, mode='direct': {'param': prm, 'node': nd['id'], 'prop': pr, 'mode': mode, 'map': []}
    bindings = [b('label', label, 'text'), b('label', label, 'visible', 'visible_when_present'),
                b('leading_icon', lead, 'icon'), b('leading_icon', lead, 'visible', 'visible_when_present'),
                b('trailing_icon', trail, 'icon'), b('trailing_icon', trail, 'visible', 'visible_when_present'),
                b('hint', hint, 'text'), b('helper', helper, 'text'), b('helper', helper, 'visible', 'visible_when_present')]
    params = [{'name': n_, 'preview': v} for n_, v in [('label', ''), ('helper', ''), ('leading_icon', ''), ('trailing_icon', ''), ('hint', 'Type here...'), ('value', '')]]
    return {'id': cid, 'name': 'TextField', 'root': root, 'params': params, 'axes': axes, 'overrides': o,
            'bindings': bindings, 'key': 'std.textfield'}

def std_nav_item(cid):
    ic = node('Icon', 'Icon', icon='home_rounded', font_size=24.0, color='secondary_text')
    tx = node('Text', 'Text', text='Home', text_style='label_small', color='secondary_text')
    root = node('Column', 'Column', main_align='center', cross_align='center', gap=2.0, width='fill', height='fill',
                padding=[0.0, 6.0, 0.0, 6.0], children=[ic, tx])
    axes = [{'name': 'Selected', 'options': ['false', 'true'], 'default': 0, 'toggle': True}]
    o = [{'axis': 0, 'option': 1, 'node': ic['id'], 'patch': {'color': 'primary_text'}},
         {'axis': 0, 'option': 1, 'node': tx['id'], 'patch': {'color': 'primary_text', 'text_style': 'label_medium'}}]
    b = lambda prm, nd, pr: {'param': prm, 'node': nd['id'], 'prop': pr, 'mode': 'direct', 'map': []}
    return {'id': cid, 'name': 'NavItem', 'root': root,
            'params': [{'name': 'label', 'preview': 'Home'}, {'name': 'icon', 'preview': 'home_rounded'}, {'name': 'target', 'preview': ''}],
            'axes': axes, 'overrides': o, 'bindings': [b('label', tx, 'text'), b('icon', ic, 'icon')], 'key': 'std.nav_item'}

def std_bottom_nav(cid):
    slot = node('Container', '$slot', width='fill')
    row = node('Row', 'Row', main_align='space_around', cross_align='center', width='fill', children=[slot])
    root = node('Container', 'Container', fill='surface', border_width=1.0, border_color='divider', border_sides=2,
                padding=[0.0, 4.0, 0.0, 6.0], width='fill', height='fill', align_x=-1.0, align_y=-1.0, children=[row])
    return {'id': cid, 'name': 'Bottom Nav', 'root': root, 'params': [], 'axes': [], 'overrides': [], 'bindings': [],
            'key': 'std.bottom_nav'}

def std_switch(cid):
    sw = node('Switch', 'Switch', checked=False, width=52.0, height=32.0)
    tx = node('Text', 'Text', text='', text_style='body_medium', color='primary_text', padding=[8.0, 0.0, 0.0, 0.0], visible=False)
    root = node('Row', 'Row', cross_align='center', width='hug', children=[sw, tx])
    axes = [{'name': 'Variant', 'options': ['Android', 'iOS', 'iOS 26+'], 'default': 0, 'toggle': False},
            {'name': 'Active', 'options': ['false', 'true'], 'default': 0, 'toggle': True}]
    o = [{'axis': 1, 'option': 1, 'node': sw['id'], 'patch': {'checked': True}}]
    return {'id': cid, 'name': 'Switch', 'root': root, 'params': [{'name': 'label', 'preview': ''}], 'axes': axes,
            'overrides': o, 'key': 'std.switch',
            'bindings': [{'param': 'label', 'node': tx['id'], 'prop': 'text', 'mode': 'direct', 'map': []},
                         {'param': 'label', 'node': tx['id'], 'prop': 'visible', 'mode': 'visible_when_present', 'map': []}]}

def std_checkbox(cid):
    box = node('Checkbox', 'Checkbox', checked=True, width=20.0, height=20.0, radius=0.0)
    tx = node('Text', 'Text', text='Email Notifications', text_style='body_medium', color='primary_text', max_lines=1)
    sub = node('Text', 'Text', text='Receive weekly updates', text_style='body_small', color='secondary_text', max_lines=1)
    col = node('Column', 'Column', gap=2.0, width='fill', children=[tx, sub])
    root = node('Row', 'Row', gap=8.0, cross_align='center', width='fill', height='fill', children=[box, col])
    axes = [{'name': 'Is Checked', 'options': ['false', 'true'], 'default': 1, 'toggle': True},
            {'name': 'Has Subtitle', 'options': ['false', 'true'], 'default': 1, 'toggle': True},
            {'name': 'Disabled', 'options': ['false', 'true'], 'default': 0, 'toggle': True}]
    o = [{'axis': 0, 'option': 0, 'node': box['id'], 'patch': {'checked': False}},
         {'axis': 1, 'option': 0, 'node': sub['id'], 'patch': {'visible': False}},
         {'axis': 2, 'option': 1, 'node': root['id'], 'patch': {'opacity': 0.5}}]
    b = lambda prm, nd: {'param': prm, 'node': nd['id'], 'prop': 'text', 'mode': 'direct', 'map': []}
    return {'id': cid, 'name': 'Checkbox', 'root': root, 'axes': axes, 'overrides': o, 'key': 'std.checkbox',
            'params': [{'name': 'label', 'preview': 'Email Notifications'}, {'name': 'subtitle', 'preview': 'Receive weekly updates'}],
            'bindings': [b('label', tx), b('subtitle', sub)]}

def std_accordion(cid):
    items = []; o = []; bindings = []
    for i in (1, 2, 3):
        title = node('Text', 'Text', text='Title', font_size=15.0, weight=500.0, color='primary_text', max_lines=2, width='fill')
        ic = node('Icon', 'Icon', icon='remove' if i == 1 else 'add', font_size=20.0, color='primary_text')
        row = node('Row', 'Row', main_align='space_between', cross_align='center', gap=12.0, width='fill', children=[title, ic])
        head = node('Container', 'Container', fill='background', padding=[16.0] * 4, width='fill', align_x=-1.0, align_y=-1.0, children=[row])
        line = node('Container', 'Container', height=1.0, fill='divider', width='fill')
        body_t = node('Text', 'Text', text='', font_size=15.0, weight=400.0, color='secondary_text', line_height=1.5)
        body = node('Container', 'Container', fill='surface', padding=[16.0] * 4, width='fill', align_x=-1.0, align_y=-1.0,
                    visible=(i == 1), children=[body_t])
        line2 = node('Container', 'Container', height=1.0, fill='divider', width='fill', visible=(i != 3))
        col = node('Column', 'AccordionItem', cross_align='stretch', width='fill', children=[head, line, body, line2])
        items.append(col)
        default = 1 if i == 1 else 0
        other = 1 - default
        o.append({'axis': i - 1, 'option': other, 'node': body['id'], 'patch': {'visible': other == 1}})
        o.append({'axis': i - 1, 'option': other, 'node': ic['id'], 'patch': {'icon': 'remove' if other == 1 else 'add'}})
        bindings.append({'param': f'title_{i}', 'node': title['id'], 'prop': 'text', 'mode': 'direct', 'map': []})
        bindings.append({'param': f'content_{i}', 'node': body_t['id'], 'prop': 'text', 'mode': 'direct', 'map': []})
    col = node('Column', 'Column', cross_align='stretch', width='fill', children=items)
    root = node('Container', 'Container', fill='surface', radius=4.0, border_width=1.0, border_color='divider',
                width='fill', height='fill', align_x=-1.0, align_y=-1.0, children=[col])
    axes = [{'name': f'Open {i}', 'options': ['false', 'true'], 'default': 1 if i == 1 else 0, 'toggle': True} for i in (1, 2, 3)]
    params = [{'name': f'{k}_{i}', 'preview': ''} for i in (1, 2, 3) for k in ('title', 'content')]
    return {'id': cid, 'name': 'Accordion', 'root': root, 'params': params, 'axes': axes, 'overrides': o,
            'bindings': bindings, 'key': 'std.accordion'}

STD = {'std.button': std_button, 'std.textfield': std_textfield, 'std.nav_item': std_nav_item,
       'std.bottom_nav': std_bottom_nav, 'std.switch': std_switch, 'std.checkbox': std_checkbox,
       'std.accordion': std_accordion}

# ------------------------------------------------------------------ theme

def theme():
    cols = THEME['colors']
    ts = THEME['text_styles']
    return {
        'name': 'MediConnect',
        'font_primary': THEME['fonts']['primary'].replace('google:', ''),
        'font_secondary': THEME['fonts']['secondary'].replace('google:', ''),
        'light': [[k, v] for k, v in cols['light'].items()],
        'dark': [[k, v] for k, v in cols['dark'].items()],
        'text_styles': [[k, {'size': float(v['size']), 'weight': int(v['weight']), 'height': float(v['height'])}] for k, v in ts.items()],
        'spacing': [[k, float(v)] for k, v in THEME['spacing'].items()],
        'radii': [[k, float(v)] for k, v in THEME['radii'].items()],
    }

# ------------------------------------------------------------------ main

def main():
    comps = SRC['components']
    used = [k for k in comps if k != 'std.accordion_item']
    comp_ids = {k: 100 + i for i, k in enumerate(used)}
    meta = {}
    for k in used:
        c = comps[k]
        names = [p['name'] for p in c.get('props') or []]
        axes = [{'key': v['key'], 'options': v['options'],
                 'default': v['options'].index(v.get('default_option')) if v.get('default_option') in v['options'] else 0}
                for v in c.get('variants') or []]
        root = tree_from_list(c['nodes'])
        meta[k] = {'name': c['display_name'], 'param_names': set(names), 'axes': axes,
                   'wants_max': False, 'expanded': is_expanded(root.get('properties') or {})}
    ctx0 = Ctx(comp_ids, meta)
    for k in used:
        root = tree_from_list(comps[k]['nodes'])
        meta[k]['wants_max'] = wants_max(root, ctx0) or (root['type'] == 'container' and any(wants_max(c, ctx0) for c in root['children']))
    components = []
    for k in used:
        if k in STD:
            components.append(STD[k](comp_ids[k]))
        else:
            components.append(custom_component(k, comps[k], ctx0, comp_ids[k]))
    # std components: params of instances come from the template's props
    frames = []
    for fid in FRAME_ORDER:
        s = json.load(open(os.path.join(DATA, 'screens', fid + '.json')))
        root = convert(s['root'], None, ctx0)[0]
        w, h = s['width'], s['height']
        frames.append({'id': nid(), 'name': s['name'], 'device': 'phone-max' if (w, h) == (440, 956) else 'custom',
                       'x': s['x'], 'y': s['y'], 'w': w, 'h': h, 'root': root, 'prompt': ''})
    for c in components:
        c.pop('key', None); c.pop('full_width_axis', None)
        # an override keeps the node's whole look in that variant (base + what changes)
        nodes = {}
        def index(nn):
            nodes[nn['id']] = nn
            for ch in nn['children']:
                index(ch)
        index(c['root'])
        for o in c['overrides']:
            base = {k: v for k, v in nodes[o['node']].items() if k not in ('id', 'type', 'name', 'children')}
            base.update(o.pop('patch'))
            o['props'] = base
    design = {'id': 1, 'name': 'MediConnect', 'theme': theme(), 'dark': False, 'frames': frames,
              'components': components, 'comments': [], 'prompts': ['une application pour la medecin'], 'updated': 0}
    out = os.path.join(DATA, 'mediconnect_design.json')
    json.dump(design, open(out, 'w'), ensure_ascii=False, separators=(',', ':'))
    n_nodes = 0
    def count(nn):
        return 1 + sum(count(c) for c in nn['children'])
    for f in frames:
        n_nodes += count(f['root'])
    print('frames', len(frames), 'nodes', n_nodes, 'components', len(components), 'bytes', os.path.getsize(out))

if __name__ == '__main__':
    main()
