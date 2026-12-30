// Who plays: the controller on the page, or a real one. A real one plays as soon as it is used, and its screen comes up by
// itself. What it doesn't have is left to the pointer, and the line over the drawing says what that is.
import {mark, put, touch} from './dom.js';

/** What to call the things that a controller can lack, each by what its controls are called. */
const parts = [
  [/_trackpad$/, ({length}) => length > 1 ? 'trackpads' : 'touchpad'],
  [/stick\/touch$/, () => 'stick touch'],
  [/\/button_back_/, () => 'back buttons'],
  [/\/button_capture$/, () => 'Mute'],
  [/^gyro$/, () => 'gyro'],
];
const list = words => words.join(', ').replace(/, ([^,]*)$/, ' and $1');
/** What it lacks, in words. */
const lacks = beyond => parts.flatMap(([what, name]) => {
  const those = beyond.filter(id => what.test(id));
  return those.length ? [name(those)] : [];
});

export class Player {
  constructor(find, act) {
    [this.status, this.calibrate, this.connect, this.down, this.help] = ['input-status', 'calibrate', 'connect', 'put-down', 'connection'].map(find);
    this.connect.addEventListener('click', () => {
      find('help').hidePopover();
      act('connect', false);
    });
    this.help.addEventListener('click', event => {
      if (this.own) {
        event.preventDefault();
        act('disconnect');
      }
    });
    const usb = find('over-usb');
    usb.hidden = !navigator.usb;
    usb.addEventListener('click', () => { find('help').hidePopover(); act('connect', true); });
    this.calibrate.addEventListener('click', () => act('calibrate'));
    this.down.addEventListener('click', () => act('select', undefined));
  }
  update({live, beyond, rail, input}) {
    const {source, remote, connection, status, reporting, error, trouble, unread, name} = input;
    this.own = Boolean(connection?.connected);
    put(this.help, this.own ? 'Disconnect' : 'Connect');
    // A phone has no way to read a controller's own reports, so there is nothing to connect there.
    mark(this.help, 'hidden', remote || !navigator.hid && touch.matches);
    mark(this.calibrate, 'hidden', !source || !reporting || beyond.includes('gyro'));
    put(this.status, error || trouble || (remote && reporting ? 'Playing with your controller' : remote || source && !reporting ? status : unread ? `${unread} is there, but this page can’t tell its buttons apart` : ''));
    mark(this.status, 'data-error', Boolean(error || trouble));
    this.line = live && reporting && name ? this.playing(input, lacks(beyond)) : '';
    // It stands beside that line, which is there while nothing is held.
    mark(this.down, 'hidden', !this.line || Boolean(rail) || remote);
  }
  /** One line on a phone, and two at most. */
  playing({name, more, stand_in}, without) {
    if (!without.length) return `Your ${name} plays.`;
    if (touch.matches) return `${name} plays. Tap the rest here.`;
    const steam = stand_in ? ' While Steam runs, any controller can look like one of these.' : '';
    return `${name} plays. Use the mouse for the ${list(without)}${more && navigator.hid ? ', or connect it above' : ''}.${steam}`;
  }
}
