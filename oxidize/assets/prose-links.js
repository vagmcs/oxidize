// Intercept link clicks inside article prose content.
//
// Dioxus web registers a global click listener in the *bubble* phase that can
// swallow events for DOM nodes it doesn't own (i.e. nodes created by
// dangerous_inner_html).  By listening in the *capture* phase we run first,
// open the link in a new tab ourselves, and stop the event before Dioxus
// ever sees it.
document.addEventListener('click', function (e) {
    // Walk up from the clicked element to find an <a> ancestor.
    var el = e.target;
    while (el && el.nodeName !== 'A') {
        el = el.parentElement;
    }

    // Only handle links that live inside a .prose container.
    if (!el || el.nodeName !== 'A' || !el.closest('.prose')) {
        return;
    }

    var href = el.getAttribute('href');
    if (!href || href.startsWith('#')) {
        return; // anchor-only links – let them be
    }

    e.preventDefault();
    e.stopImmediatePropagation();
    window.open(href, '_blank', 'noopener,noreferrer');
}, true /* capture phase */);
