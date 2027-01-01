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

// Keep the native popover for light dismissal, Escape and focus restoration.
// The layout picker has several groups, the system picker commits one choice.
export function picker(trigger, panel) {
  trigger.setAttribute('popovertarget', panel.id);
  trigger.classList.add('picker-trigger');
  panel.classList.add('picker-panel');
  panel.addEventListener('toggle', () => {
    const open = panel.matches(':popover-open');
    trigger.setAttribute('aria-expanded', String(open));
    if (open && trigger.matches(':focus-visible')) panel.querySelector('[aria-pressed=true]')?.focus();
  });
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
  trigger.append(document.createElement('span'),find('layout-choice').querySelector('svg').cloneNode(true));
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
    trigger.firstChild.textContent = os.selectedOptions[0]?.text ?? 'Your system';
    choices.forEach((item,i) => item.setAttribute('aria-pressed',String(os.selectedIndex === i)));
  };
  os.addEventListener('change', refresh);
  new MutationObserver(refresh).observe(os.closest('dialog'), {attributes:true, attributeFilter:['open']});
  refresh();
}
