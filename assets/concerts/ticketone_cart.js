(() => {
  if (location.origin !== 'https://www.ticketone.it' || window.top !== window) return;
  window.__sonarpadCart = null;
  const send = data => window.__sonarpadCart = data;
  const abort = new AbortController();
  const timeout = setTimeout(() => abort.abort(), 8000);
  (async () => {
    try {
      const r = await fetch('/api/shoppingCart?ignoreDataLayer=true&affiliate=ITT', {
        method: 'GET', credentials: 'same-origin', cache: 'no-store',
        headers: {'Accept': 'application/json'}, signal: abort.signal
      });
      if (!r.ok) { send({status: 'http', http: r.status}); return; }
      if (!(r.headers.get('content-type') || '').includes('application/json')) {
        send({status: 'unexpected'}); return;
      }
      const d = await r.json();
      if (!d || d.page !== 'shoppingcart' || !d.order) {
        send({status: 'unexpected'}); return;
      }
      const authenticated = Number(d.customer?.customerId) > 0;
      const count = d.order.numberOfTickets;
      const amountMilli = d.order.totalAmountInt;
      if (!Number.isSafeInteger(count) || count < 0 ||
          !Number.isSafeInteger(amountMilli) || amountMilli < 0) {
        send({status: 'unexpected'}); return;
      }
      send({status: 'ok', authenticated, count, amountMilli});
    } catch (_) { send({status: 'unavailable'}); }
    finally { clearTimeout(timeout); }
  })();
})();