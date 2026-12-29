package no.michelli.penpal;

import android.content.Intent;

/** A text that was marked in another app. It is put right here and goes back there. */
public class Lent extends Page {
    @Override String host() { return "lent.invalid"; }

    @Override String text() {
        CharSequence text = getIntent().getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT);
        return text == null ? "" : text.toString();
    }

    /** Some texts can only be read, and then what was put right is copied. */
    private boolean onlyRead() { return getIntent().getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false); }

    @Override String button() { return onlyRead() ? "Copy and close" : "Put it back"; }

    @Override void give(String text) {
        if (onlyRead()) copy(text);
        else setResult(RESULT_OK, new Intent().putExtra(Intent.EXTRA_PROCESS_TEXT, text));
        finish();
    }
}
