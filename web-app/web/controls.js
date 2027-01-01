import {h, mark, put} from './dom.js';

// The selector stores a power of two. Rust takes the denominator, never the slot.
const steps = [64,32,16,8,4,2,1];
export class Speed {
  constructor(find, id, change) {
    this.input = find(id);
    this.output = find(id + '-now');
    Object.assign(this.input, {min:0, max:steps.length - 1, step:1});
    this.set(8);
    this.input.oninput = () => {
      this.set(this.scale);
      change(this.scale);
    };
  }
  get scale() { return steps[this.input.valueAsNumber]; }
  set(scale, locked = false) {
    this.input.value = steps.indexOf(scale);
    this.input.disabled = locked;
    const label = scale === 1 ? '1×' : '1/' + scale + '×';
    if (this.output.textContent !== label) {
      this.output.textContent = label;
      this.input.setAttribute('aria-valuetext', label);
    }
  }
}

// Append one quiet action to the existing hit target. The caller owns open state.
const labels = {picker:['Change','Close'], section:['Show','Hide'], lessons:['Show lessons','Hide lessons']};
function action(trigger, kind) {
  const text = h('span', {class:'control-action'});
  trigger.append(text);
  return open => put(text, labels[kind][open ? 1 : 0]);
}

export function disclosure(trigger, panel, kind = 'section') {
  const label = action(trigger, kind);
  mark(trigger, 'aria-controls', panel.id);
  return open => {
    panel.hidden = !open;
    mark(trigger, 'aria-expanded', String(open));
    label(open);
  };
}

export function summaryActions() {
  for (const summary of document.querySelectorAll('details > summary')) {
    const details = summary.parentNode;
    const label = action(summary, 'section');
    const refresh = () => label(details.open);
    details.addEventListener('toggle', refresh);
    refresh();
  }
}

// Both menus stay attached to their trigger, including inside a scrolling dialog.
// Leave the trigger exposed and scroll the choices if neither side has enough room.
function placePicker(trigger, panel) {
  const box = trigger.getBoundingClientRect();
  const gap = 6;
  const below = innerHeight - box.bottom - 2 * gap;
  const above = box.top - 2 * gap;
  const style = panel.style;
  style.minWidth = box.width + 'px';
  style.left = Math.max(gap, Math.min(box.left, innerWidth - panel.offsetWidth - gap)) + 'px';
  const up = below < panel.scrollHeight + 2 && above > below;
  style.maxHeight = Math.max(0, up ? above : below) + 'px';
  style.top = (up ? box.top - gap - panel.offsetHeight : box.bottom + gap) + 'px';
}

// Move only the list. A page scroll here would move the trigger and lesson too.
export function revealSelection(list, item) {
  if (!item?.getClientRects().length) return;
  const top = list.getBoundingClientRect().top + list.clientTop;
  const box = item.getBoundingClientRect();
  if (box.top < top || box.bottom > top + list.clientHeight) {
    list.scrollTop += box.top - top + (box.height - list.clientHeight) / 2;
  }
}

// Keep the native popover for light dismissal, Escape and focus restoration.
// The layout picker has several groups, the system picker commits one choice.
export function picker(trigger, panel) {
  trigger.setAttribute('popovertarget', panel.id);
  trigger.classList.add('picker-trigger');
  panel.classList.add('picker-panel');
  const label = action(trigger, 'picker');
  const place = () => placePicker(trigger, panel);
  // Selecting a longer value can wrap a field while the viewport stays unchanged.
  const size = new ResizeObserver(place);
  const scroll = trigger.closest('dialog') ?? window;
  // Multiple fields can be selected. Remember which one was edited last.
  let recent;
  panel.addEventListener('click', event => {
    const button = event.target.closest('button');
    if (button) recent = button;
  });
  const refresh = () => {
    const open = panel.matches(':popover-open');
    mark(trigger, 'aria-expanded', String(open));
    label(open);
    if (open) {
      place();
      size.observe(trigger);
      window.addEventListener('resize', place);
      scroll.addEventListener('scroll', place);
    } else {
      size.disconnect();
      window.removeEventListener('resize', place);
      scroll.removeEventListener('scroll', place);
    }
    if (open) {
      const first = panel.querySelector('[aria-pressed=true]');
      const item = panel.contains(recent) && recent.matches('[aria-pressed=true]') ? recent : first;
      revealSelection(panel, item);
      if (trigger.matches(':focus-visible')) item?.focus({preventScroll:true});
    }
  };
  refresh();
  // Native popovers can accept a second input before the queued toggle event.
  // Place the panel as soon as showPopover() completes, including on a rapid reopen.
  panel.addEventListener('beforetoggle', () => queueMicrotask(refresh));
  panel.addEventListener('toggle', refresh);
  panel.addEventListener('keydown', event => {
    const buttons = [...panel.querySelectorAll('button:enabled')].filter(b => b.getClientRects().length);
    const index = buttons.indexOf(event.target);
    const to = {Home:0, End:buttons.length - 1, ArrowDown:index+1, ArrowUp:index-1,
      ArrowRight:index+1, ArrowLeft:index-1}[event.key];
    if (to == null) return;
    event.preventDefault();
    buttons[(to + buttons.length) % buttons.length]?.focus();
  });
}

export function systemPicker(find) {
  const os = find('template-os');
  const trigger = find('system-choice'), menu = find('systems');
  const name = trigger.querySelector('.system-name');
  picker(trigger, menu);
  const choices = [...os.options].map(option => {
    const item = document.createElement('button');
    item.type = 'button';
    item.textContent = option.text;
    item.onclick = () => {
      os.value = option.value;
      os.dispatchEvent(new Event('change'));
      menu.hidePopover();
      trigger.focus();
    };
    return item;
  });
  menu.querySelector('.pick').append(...choices);
  const refresh = () => {
    put(name, os.selectedOptions[0]?.text ?? 'Your system');
    choices.forEach((item,i) => item.setAttribute('aria-pressed',String(os.selectedIndex === i)));
  };
  os.addEventListener('change', refresh);
  new MutationObserver(refresh).observe(os.closest('dialog'), {attributes:true, attributeFilter:['open']});
  refresh();
}
