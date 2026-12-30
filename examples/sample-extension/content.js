(function () {
  if (document.getElementById('ferrum-scroll-progress')) return;
  const bar = document.createElement('div');
  bar.id = 'ferrum-scroll-progress';
  const mount = () => {
    if (!document.body) return;
    document.body.appendChild(bar);
    const update = () => {
      const h = document.documentElement.scrollHeight - window.innerHeight;
      const pct = h > 0 ? Math.min(100, (window.scrollY / h) * 100) : 0;
      bar.style.width = pct.toFixed(1) + '%';
    };
    window.addEventListener('scroll', update, { passive: true });
    update();
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mount, { once: true });
  } else {
    mount();
  }
})();
