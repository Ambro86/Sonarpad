function startLa7Episode(page) {
    // Match the episode selected in Sonarpad even if the site adds tracking parameters.
    const expected = new URL(page);
    const onEpisode = () => location.origin === expected.origin && location.pathname === expected.pathname;
    const sessionKey = 'sonarpad.la7.autoplay:' + expected.pathname;
    if (!onEpisode() || sessionStorage.getItem(sessionKey) === 'done') return;

    const label = button => (button.getAttribute('aria-label') || button.title || button.textContent).trim().toLowerCase();
    const isPlay = text => ['play video', 'play', 'riproduci video', 'riproduci'].includes(text);
    const mediaPlayer = () => document.querySelector('main video')?.parentElement
        || document.querySelector('main .aspect-video');
    const clicked = new WeakMap();
    let declinedButton;
    let firstTime;
    const stop = () => {
        clearInterval(timer);
        document.removeEventListener('click', manualAction, true);
        window.removeEventListener('pagehide', stop);
    };
    function finish() {
        sessionStorage.setItem(sessionKey, 'done');
        stop();
    }
    function manualAction(event) {
        const button = event.target.closest?.('button,[role="button"]');
        if (event.isTrusted && button && mediaPlayer()?.contains(button)) finish();
    }
    const deadline = Date.now() + 180000;
    const timer = setInterval(() => {
        if (!onEpisode() || Date.now() > deadline) return stop();
        // The confirmation in Sonarpad explicitly offers LA7's no-consent choice.
        const decline = document.querySelector('#btn_donotaccept');
        if (decline?.getClientRects().length && label(decline) === 'continua senza accettare') {
            if (declinedButton !== decline) {
                declinedButton = decline;
                decline.click();
            }
            return;
        }
        const player = mediaPlayer();
        if (!player) return;
        const video = player.querySelector('video');
        if (video && !video.paused && video.readyState >= 3) {
            firstTime ??= video.currentTime;
            if (video.currentTime - firstTime >= 2) return finish();
        } else {
            firstTime = undefined;
        }
        for (const button of player.querySelectorAll('button,[role="button"]')) {
            const text = label(button);
            if (!isPlay(text) || button.matches(':disabled,[aria-disabled="true"]')) continue;
            if (clicked.get(button) === text) continue;
            const rect = button.getBoundingClientRect();
            const top = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
            if (!top || !button.contains(top)) continue;
            clicked.set(button, text);
            button.click();
            break;
        }
    }, 300);
    document.addEventListener('click', manualAction, true);
    window.addEventListener('pagehide', stop, {once: true});
}
