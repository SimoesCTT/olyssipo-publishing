// OLYSSIPO submission form: builds a structured submission record.
// No manuscript is uploaded anywhere by this page.
(function () {
  var form = document.getElementById('submission-form');

  function record() {
    var data = new FormData(form);
    return {
      type: 'olyssipo-submission',
      version: 1,
      author: data.get('author'),
      email: data.get('email'),
      title: data.get('title'),
      language: data.get('language'),
      format: data.get('format'),
      word_count: Number(data.get('word_count')) || null,
      description: data.get('description'),
      submitted_at: new Date().toISOString()
    };
  }

  form.addEventListener('submit', function (e) {
    e.preventDefault();
    var rec = record();
    var blob = new Blob([JSON.stringify(rec, null, 2)], { type: 'application/json' });
    var a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'olyssipo-submission.json';
    a.click();
    URL.revokeObjectURL(a.href);
  });

  document.getElementById('issue-btn').addEventListener('click', function () {
    if (!form.reportValidity()) return;
    var rec = record();
    // Public issue: never include the author's email address.
    var body = [
      '## Book submission', '',
      '- **Author:** ' + rec.author,
      '- **Title:** ' + rec.title,
      '- **Language:** ' + rec.language,
      '- **Format:** ' + rec.format,
      '- **Word count:** ' + (rec.word_count || 'not stated'), '',
      rec.description, '',
      '_Manuscript not attached. Publisher to contact author privately._'
    ].join('\n');
    var url = 'https://github.com/SimoesCTT/olyssipo-publishing/issues/new'
      + '?template=submission.md'
      + '&title=' + encodeURIComponent('Submission: ' + rec.title)
      + '&body=' + encodeURIComponent(body);
    window.open(url, '_blank', 'noopener');
  });
})();
