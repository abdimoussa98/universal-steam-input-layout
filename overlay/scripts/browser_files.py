"""The downloads: six layouts, saved to a folder at once or one at a time, and what the page says when that fails."""
import re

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
    ids = [browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': f'{{{source}}}'})['identifier'] for source in scripts]
    browser.reload()
    for one in ids:
        browser.cdp('Page.removeScriptToEvaluateOnNewDocument', {'identifier': one})
    browser.click('#download')
    browser.wait(lambda: browser.js('return document.querySelector("#downloads").open'), 'the downloads open')
    said(browser, '6 loose VDF files')


def unnamed(browser):
    """Changed numbers without a suffix: only the originals can be downloaded, and both ways to the downloads lead to the field."""
    asked = lambda: browser.js('const field = document.querySelector("#sens-suffix"); return document.activeElement === field && field.getAttribute("aria-invalid") === "true"')
    browser.click('#sens-download')
    assert asked() and not browser.js('return document.querySelector("#downloads").open'), 'that page asks for the suffix instead'
    browser.js('location.hash = ""')
    browser.wait(lambda: browser.js('return document.querySelector("#sensitivity").hidden'), 'the playground')
    browser.click('#download')
    said(browser, '6 loose VDF files')
    assert 'needs a suffix' in browser.text('#downloads .yours') and browser.js('return document.querySelector("#download-mine").parentNode.hidden'), 'there is no way to have them without'
    names = browser.js('return [...document.querySelectorAll("#downloads .layout-list a")].every(link => link.download === link.dataset.filename)')
    assert names, 'these are the originals'
    assert browser.text('#download-change') == 'Add a suffix'
    browser.click('#download-change')
    browser.wait(asked, 'which goes to the field')


def chosen(browser):
    """What the visitor set under Sensitivity is in the files, under names of their own, and the originals stay a click away."""
    line = lambda: browser.text('#downloads .yours')
    assert line() == 'With the layout’s own sensitivity.' and browser.js('return document.querySelector("#download-mine").parentNode.hidden')
    browser.click('#download-change')
    browser.wait(lambda: browser.js('return !document.querySelector("#downloads").open && document.activeElement.id === "sensitivity" && document.querySelector(".play").hidden'), 'Change it goes to the page')
    browser.js("const field = document.querySelector('#sens-rws'); field.value = 3.5; field.dispatchEvent(new Event('input'))")
    browser.js('saved = {}')
    unnamed(browser)
    browser.js("const field = document.querySelector('#sens-suffix'); field.value = 'my aim'; field.dispatchEvent(new Event('input'))")
    browser.click('#sens-download')
    browser.wait(lambda: browser.js('return document.querySelector("#downloads").open'), 'that page has a way to the downloads as well')
    said(browser, '6 loose VDF files')
    assert line().startswith('Your sensitivity: RWS 3.50, '), line()
    browser.click('#save-layouts')
    said(browser, 'Saved 6 files to templates.')
    files = browser.js("return Promise.all(Object.entries(saved).map(async ([name, bytes]) => [name, new TextDecoder().decode(bytes)])).then(all => all)")
    for name, text in files:
        assert name.endswith('_my-aim.vdf') and re.search(r'"gyro_natural_sensitivity"\s+"350"', text) and re.search(r'^\t"title"\s+"[^"]* :: my aim"$', text, re.M), name
    browser.click('#save-layouts')
    said(browser, 'Saved 0 files to templates. 6 identical files already present.')
    browser.click('#downloads .layout-list a')
    said(browser, '_my-aim.vdf')
    browser.click('#download-own')
    browser.click('#save-layouts')
    said(browser, 'Saved 6 files to templates.')
    assert len(browser.js('return Object.keys(saved)')) == 12, 'the originals beside them'
    browser.click('#download-mine')
    # A file that has them somewhere else: here the whole of it is something else, with the size and the mark it should have.
    browser.js("""window.decode = TextDecoder.prototype.decode; TextDecoder.prototype.decode = function (...bytes) {
      // The page reads the layout with one of these too, and that has to stay as it is.
      const text = decode.apply(this, bytes);
      return text.startsWith('"controller_mappings"') ? '"controller_mappings" { }' : text;
    }; saved = {}""")
    browser.click('#save-layouts')
    said(browser, 'can’t take your sensitivity: it has no title. Choose “As it comes” for the original.')
    assert browser.js('TextDecoder.prototype.decode = decode; return Object.keys(saved).length') == 0, 'nothing is saved then'
    browser.click('.close-downloads')
    browser.wait(lambda: browser.js('return document.activeElement.id === "sens-download"'), 'closing gives the focus back to what opened it')
    browser.js('location.hash = ""')


def downloads(browser):
    browser.cdp('Page.enable', {})
    loaded(browser, FAKES)
    assert browser.js('return document.querySelectorAll("#downloads .layout-list a").length') == 6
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
    for words in ('Saved 6 files to templates.', 'Saved 0 files to templates. 6 identical files already present.'):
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
    browser.click('#downloads .layout-list a')
    said(browser, 'Sent ')
    assert browser.js('return sent[0]').endswith('_my-aim.vdf'), 'without a picker it goes to the downloads'
    browser.click('#download-own')
    assert browser.js('return document.querySelector("#save-layouts").hidden'), 'no folder to choose where the browser has no picker'
    href = browser.js('const link = document.querySelector("#downloads .layout-list a"); return [link.download, link.getAttribute("href")]')
    assert href[0].endswith('.vdf') and href[0] in href[1], 'each is a plain link there'
    browser.js('localStorage.clear()')
    browser.reload()
    print('PASS: six layouts to download, to a folder or one at a time, and what goes wrong is said and changes nothing', flush=True)
