"""The downloads: every layout, saved to a folder at once or one at a time, and what the page says when that fails."""
import re

from browser_labels import TRUTH


def packaged(browser):
    """Include generic VDFs too, even though they have no controller drawing fixture."""
    return {file.name for file in (browser.args.bundle / 'layouts').glob('*.vdf')}


# A folder and a file as the browser's own pickers hand them over, and no way to GitHub, so that the page offers the
# layouts that came with it.
FAKES = """window.saved = {}; window.picked = {};
  const real = window.fetch;
  window.fetch = (url, options) => String(url).includes('api.github.com') ? Promise.reject(new TypeError('offline')) : real(url, options);
  const file = name => ({name, getFile: async () => new Blob([saved[name]]), createWritable: async () => ({
    write: async bytes => { if (picked.full) throw new Error('The disk is full.'); saved[name] = bytes; }, close: async () => {}, abort: async () => {}})});
  const answer = make => async options => {
    if (picked.cancel) throw new DOMException('', 'AbortError');
    return make(options);
  };
  window.showDirectoryPicker = answer(() => ({name: 'templates', getFileHandle: async (name, options) => {
    if (!options?.create && !(name in saved)) throw new DOMException('', 'NotFoundError');
    return file(name);
  }}));
  window.showSaveFilePicker = answer(options => file(options.suggestedName));
  Object.defineProperty(navigator, 'clipboard', {value: {writeText: async text => { if (picked.cancel) throw new Error('no'); picked.text = text; }}});"""
# The same page in a browser that has no such pickers: it sends files to its downloads.
NONE = """delete window.showDirectoryPicker; delete window.showSaveFilePicker; delete Window.prototype.showDirectoryPicker; delete Window.prototype.showSaveFilePicker;
  window.sent = []; HTMLAnchorElement.prototype.click = function () { sent.push(this.download); };"""


def said(browser, words):
    browser.wait(lambda: words in browser.text('#downloads [role=status]'), f'the downloads say "{words}", not "{browser.text("#downloads [role=status]")}"')


def loaded(browser, *scripts):
    """The page once more, with what these put in place before it starts."""
    total = len(packaged(browser))
    ids = [browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': f'{{{source}}}'})['identifier'] for source in scripts]
    browser.reload()
    for one in ids:
        browser.cdp('Page.removeScriptToEvaluateOnNewDocument', {'identifier': one})
    browser.click('#download')
    browser.wait(lambda: browser.js('return document.querySelector("#downloads").open'), 'the downloads open')
    said(browser, f'{total} loose VDF files')
    if not browser.js('return document.querySelector("#manual").open'):
        browser.click('#manual summary')


def chosen(browser):
    """What the visitor set under Sensitivity is in the files, under names of their own, and the originals stay a click away."""
    total = len(packaged(browser))
    line = lambda: browser.text('#downloads .yours')
    assert line() == 'Using layout defaults.'
    browser.click('#customize summary')
    browser.js("""const field = document.querySelector('#file-rws'); field.value = 4; field.dispatchEvent(new Event('input'))""")
    assert 'RWS 4.00' in line()
    assert browser.text('#manual .file-title') == 'Save custom files'
    browser.wait(lambda: browser.js("""const files = document.querySelector('#manual');
        return files.querySelector('.control-action')?.textContent === (files.open ? 'Hide' : 'Show')"""),
        'an updated file title keeps its native disclosure action')
    assert browser.js('return document.querySelector("#sens-rws").value !== "4.00"')

    def preview():
        if not browser.js('return document.querySelector("#customize").open'):
            browser.click('#customize summary')
        browser.click('#download-change')
        browser.wait(lambda: browser.js("""return !document.querySelector("#downloads").open
            && document.querySelector(".play").hidden && document.querySelector("#sensitivity").checkVisibility()
            && document.activeElement.id === "lesson-row" && document.querySelector("#lesson-row strong").textContent === "Sensitivity"
            && location.hash === "#sensitivity" """), 'preview opens the selected Sensitivity lesson and focuses its selector')
        assert browser.js('return document.querySelector("#sens-rws").value') == '4.00', 'preview copies the draft'

    preview()
    # Reopening the same preview keeps one history entry. Returning from Playground must reopen the hidden lesson.
    entries = browser.js('return history.length')
    browser.click('#download')
    preview()
    assert browser.js('return history.length') == entries
    browser.click('.pages a')
    browser.wait(lambda: browser.js('return !document.querySelector(".play").hidden'), 'back in Playground')
    browser.click('#download')
    preview()
    browser.js("const field = document.querySelector('#sens-rws'); field.value = 3.5; field.dispatchEvent(new Event('input'))")
    browser.click('#download')
    assert 'RWS 4.00' in line(), 'experiments in Guide leave downloads alone'
    browser.click('.close-downloads')
    browser.js('saved = {}')
    browser.click('#sens-download')
    browser.wait(lambda: browser.js('return document.querySelector("#downloads").open'), 'that page has a way to the downloads as well')
    said(browser, f'{total} loose VDF files')
    assert line().startswith('Your sensitivity: RWS 3.50, '), line()
    assert browser.js('return document.querySelector("#file-rws").value === "3.50"')
    browser.click('#save-layouts')
    said(browser, f'Saved {total} files to templates.')
    files = browser.js("return Promise.all(Object.entries(saved).map(async ([name, bytes]) => [name, new TextDecoder().decode(bytes)])).then(all => all)")
    for name, text in files:
        assert '_rws-3.50_dots-' in name and re.search(r'"gyro_natural_sensitivity"\s+"350"', text) and re.search(r'^\t"title"\s+"[^"]* :: rws 3\.50 :: dots \d+"$', text, re.M), name
    browser.click('#save-layouts')
    said(browser, f'Saved 0 files to templates. {total} identical files already present.')
    browser.click('#downloads .layout-list a')
    said(browser, '_rws-3.50_')
    browser.click('#download-own')
    browser.click('#save-layouts')
    said(browser, f'Saved {total} files to templates.')
    assert len(browser.js('return Object.keys(saved)')) == 2 * total, 'the originals beside them'
    browser.click('.close-downloads')
    browser.js("const field = document.querySelector('#sens-inner'); field.value = 15; field.dispatchEvent(new Event('input')); saved = {}")
    browser.click('#sens-download')
    said(browser, f'{total} loose VDF files')
    assert 'dead zones 15\u00a0% and\u00a097.7\u00a0%.' in browser.js('return document.querySelector("#downloads").textContent')
    browser.click('#save-layouts')
    said(browser, f'Saved {total} files to templates.')
    files = browser.js("return Object.entries(saved).map(([name, bytes]) => [name, new TextDecoder().decode(bytes)])")
    for name, text in files:
        assert re.search(r'_rws-3\.50_dots-\d+_deadzone-15-97\.7\.vdf$', name) and re.search(r'"deadzone_inner_radius"\s+"4915"', text), name
    browser.click('#download-mine')
    # A file that has them somewhere else: here the whole of it is something else, with the size and the mark it should have.
    browser.js("""window.decode = TextDecoder.prototype.decode; TextDecoder.prototype.decode = function (...bytes) {
      // The page reads the layout with one of these too, and that has to stay as it is.
      const text = decode.apply(this, bytes);
      return text.startsWith('"controller_mappings"') ? '"controller_mappings" { }' : text;
    }; saved = {}""")
    browser.click('#save-layouts')
    said(browser, 'can’t take your sensitivity: it has no title. Choose “Layout defaults” for the original.')
    assert browser.js('TextDecoder.prototype.decode = decode; return Object.keys(saved).length') == 0, 'nothing is saved then'
    browser.click('.close-downloads')
    browser.wait(lambda: browser.js('return document.activeElement.id === "sens-download"'), 'closing gives the focus back to what opened it')
    browser.js('location.hash = ""')


def everything(browser):
    """The command that installs every layout, for the system chosen, as a code block to copy."""
    system = lambda name: browser.js('const os = document.querySelector("#template-os"); os.value = arguments[0]; os.dispatchEvent(new Event("change"))', name)
    command = lambda: browser.js('const block = document.querySelector(".code-block"); return block.hidden ? null : block.querySelector("pre code").textContent')
    site = 'https://raw.githubusercontent.com/abdimoussa98/universal-steam-input-layout/main/install'
    system('windows')
    assert command() is None and 'your sensitivity' in browser.text('.one-line-how'), 'the command gives the originals only'
    browser.click('#download-own')
    for name, line in (('windows', f'irm {site}.ps1 | iex'), ('macos', f'bash -c "$(curl -fsSL {site}.sh)"'), ('linux', f'bash -c "$(curl -fsSL {site}.sh)"')):
        system(name)
        assert browser.js('return document.querySelectorAll("#install-steps li").length') == 3
        assert command() == line, (name, command())
    browser.js('window.copied = null; navigator.clipboard.writeText = async text => { copied = text }')
    browser.click('#copy-command')
    said(browser, 'Command copied.')
    assert browser.js('return copied') == line and browser.js('return getComputedStyle(document.querySelector("#copy-command .copied")).display') == 'block', 'a check mark says so'
    assert 'Copied' in browser.text('#copy-command')
    system('other')
    assert 'Copy command' in browser.text('#copy-command')
    assert command() is None
    system('windows')
    browser.click('#download-mine')


def downloads(browser):
    expected = packaged(browser)
    total = len(expected)
    assert total >= len(TRUTH), 'missing packaged layouts'
    browser.cdp('Page.enable', {})
    loaded(browser, FAKES)
    listed = browser.js('return [...document.querySelectorAll("#downloads .layout-list a")].map(a => a.dataset.filename)')
    assert sorted(listed) == sorted(expected), 'each packaged layout is offered once'
    assert 'bundled versions' in browser.text('#downloads .download-source'), 'without GitHub it offers what it came with, and says so'
    browser.js('picked.cancel = true')
    browser.click('#save-layouts')
    said(browser, 'Folder selection canceled. No files saved.')
    browser.click('#downloads .layout-list a')
    said(browser, 'File selection canceled. No file saved.')
    browser.click('.template-paths button')
    said(browser, 'copy it manually')
    browser.js('picked.cancel = false')
    browser.click('.template-paths button')
    said(browser, 'Template path copied.')
    assert 'templates' in browser.js('return picked.text')
    browser.js('const os = document.querySelector("#template-os"); os.value = "linux"; os.dispatchEvent(new Event("change"))')
    assert browser.js('return document.querySelectorAll(".template-paths button").length') == 4, 'the folders of each system'
    for words in (f'Saved {total} files to templates.', f'Saved 0 files to templates. {total} identical files already present.'):
        browser.click('#save-layouts')
        said(browser, words)
    name = browser.js('const name = Object.keys(saved)[0]; saved[name] = "mine"; return name')
    browser.click('#save-layouts')
    said(browser, f'No files saved. {name} already exists with different contents.')
    assert browser.js('return saved[arguments[0]]', name) == 'mine', 'what somebody changed stays'
    browser.js('saved = {}; picked.full = true')
    browser.click('#save-layouts')
    said(browser, 'No files saved. The disk is full.')
    browser.click('#downloads .layout-list a')
    said(browser, 'Could not save the file. The disk is full.')
    browser.js('picked.full = false')
    browser.click('#downloads .layout-list a')
    said(browser, 'Saved ')
    assert browser.js('return Object.values(saved).map(bytes => bytes.byteLength > 1e5)') == [True], 'one file by itself'
    browser.click('.close-downloads')
    browser.wait(lambda: browser.js('return !document.querySelector("#downloads").open && document.activeElement.id === "download"'), 'closing gives the focus back')
    loaded(browser, FAKES)
    chosen(browser)
    loaded(browser, FAKES, NONE)
    assert browser.text('#downloads .yours') == 'Using layout defaults.'
    assert '_rws-' not in browser.js('return document.querySelector("#downloads .layout-list a").download')
    browser.click('#customize summary')
    browser.js("""const field = document.querySelector('#file-rws'); field.value = 3.5; field.dispatchEvent(new Event('input'))""")
    browser.click('#downloads .layout-list a')
    said(browser, 'Sent ')
    assert '_rws-3.50_' in browser.js('return sent[0]'), 'without a picker it goes to the downloads'
    everything(browser)
    browser.click('#download-own')
    assert browser.js('return document.querySelector("#save-layouts").hidden'), 'no folder to choose where the browser has no picker'
    href = browser.js('const link = document.querySelector("#downloads .layout-list a"); return [link.download, link.getAttribute("href")]')
    assert href[0].endswith('.vdf') and href[0] in href[1], 'each is a plain link there'
    browser.js('localStorage.clear()')
    browser.reload()
    print(f'PASS: {total} layouts to download, to a folder or one at a time, and what goes wrong is said and changes nothing', flush=True)
