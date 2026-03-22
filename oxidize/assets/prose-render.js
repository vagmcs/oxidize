// Render syntax highlighting and math in a .prose element.
//
// Called from Rust via document::eval after each article mounts.
// Uses requestAnimationFrame to ensure dangerous_inner_html has been
// applied to the DOM before we query for pre/code blocks and math.
window.renderProse = function () {
    requestAnimationFrame(function () {
        var el = document.querySelector('.prose');
        if (!el) return;

        if (window.hljs) {
            hljs.configure({ ignoreUnescapedHTML: true });
            el.querySelectorAll('pre code').forEach(function (block) {
                hljs.highlightElement(block);
            });
        }

        if (window.renderMathInElement) {
            renderMathInElement(el, {
                delimiters: [
                    { left: '$$',  right: '$$',  display: true  },
                    { left: '\\[', right: '\\]', display: true  },
                    { left: '\\(', right: '\\)', display: false }
                ],
                throwOnError: false
            });
        }
    });
};
