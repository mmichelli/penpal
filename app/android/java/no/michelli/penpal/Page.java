package no.michelli.penpal;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowInsets;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

/**
 * The editor. The page itself is the one from the website, written in Blood, and it is all in the app. This only opens
 * it, and does what a page may not do by itself: save a file, print, and give a text back to another app.
 */
public class Page extends Activity {
    private static final int OPEN = 1, SAVE = 2;
    private static final String SITE = "https://mmichelli.github.io/penpal/";

    private WebView page;
    private ValueCallback<Uri[]> opened;
    private String saving = "";

    /** No such address exists or can exist. What the page keeps is kept for this name: a text from another app gets one of its own, so that it never ends up among somebody's texts. */
    String host() { return "penpal.invalid"; }
    /** The text to begin with, and null for what was here the last time. */
    String text() { return null; }
    /** What the button that gives the text back says. */
    String button() { return ""; }
    void give(String text) {}

    @Override protected void onCreate(Bundle before) {
        super.onCreate(before);
        page = new WebView(this);
        page.setBackgroundColor(getColor(R.color.paper));
        page.getSettings().setJavaScriptEnabled(true);
        page.getSettings().setDomStorageEnabled(true);
        page.getSettings().setAllowFileAccess(false);
        page.getSettings().setAllowContentAccess(true);
        page.addJavascriptInterface(new Door(), "penpal");
        page.setWebViewClient(new FromTheApp());
        page.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> done, FileChooserParams wanted) {
                if (opened != null) opened.onReceiveValue(null);
                opened = done;
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/*"), OPEN);
                return true;
            }
        });
        // The page stays clear of Android's own bars, and of the keyboard. Before Android 15 the window does that by itself.
        FrameLayout room = new FrameLayout(this);
        room.addView(page);
        if (Build.VERSION.SDK_INT >= 35) room.setOnApplyWindowInsetsListener((view, all) -> {
            Insets taken = all.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
            view.setPadding(taken.left, taken.top, taken.right, taken.bottom);
            return WindowInsets.CONSUMED;
        });
        setContentView(room);
        if (text() != null) WebStorage.getInstance().deleteOrigin("https://" + host());
        page.loadUrl("https://" + host() + "/");
    }

    @Override protected void onDestroy() {
        page.destroy();
        super.onDestroy();
    }

    void copy(String text) {
        getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Penpal", text));
    }

    @Override protected void onActivityResult(int what, int how, Intent answer) {
        Uri file = how == RESULT_OK && answer != null ? answer.getData() : null;
        if (what == OPEN && opened != null) {
            opened.onReceiveValue(file == null ? null : new Uri[] { file });
            opened = null;
        }
        if (what == SAVE && file != null) {
            try (OutputStream out = getContentResolver().openOutputStream(file, "wt")) {
                out.write(saving.getBytes(StandardCharsets.UTF_8));
            } catch (IOException | RuntimeException failed) {
                android.widget.Toast.makeText(this, "The file could not be saved", android.widget.Toast.LENGTH_LONG).show();
            }
        }
        if (what == SAVE) saving = "";
    }

    /** What the page can ask of the app. */
    private class Door {
        @JavascriptInterface public String lent() { return button(); }
        @JavascriptInterface public void give(String text) { runOnUiThread(() -> Page.this.give(text)); }
        @JavascriptInterface public void save(String name, String text) {
            runOnUiThread(() -> {
                saving = text;
                startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("text/plain").putExtra(Intent.EXTRA_TITLE, name), SAVE);
            });
        }
        @JavascriptInterface public void print() {
            runOnUiThread(() -> getSystemService(android.print.PrintManager.class)
                .print("Penpal", page.createPrintDocumentAdapter("Penpal"), null));
        }
    }

    /** Every part of the page comes from the app, and nothing from anywhere else. */
    private class FromTheApp extends WebViewClient {
        @Override public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest asked) {
            Uri where = asked.getUrl();
            String name = where.getPath() == null || where.getPath().length() < 2 ? "index.html" : where.getPath().substring(1);
            try {
                if (!host().equals(where.getHost()) || name.contains("/")) throw new IOException(name);
                InputStream file = getAssets().open("write/" + name);
                if (name.equals("index.html") && text() != null) file = begun(file);
                if (name.equals("worker.js")) file = new java.io.SequenceInputStream(getAssets().open("worker.js"), file);
                return new WebResourceResponse(kind(name), name.endsWith(".gz") ? null : "utf-8", file);
            } catch (IOException none) {
                return new WebResourceResponse("text/plain", "utf-8", 404, "Not here", null, new ByteArrayInputStream(new byte[0]));
            }
        }

        @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest asked) {
            Uri where = asked.getUrl();
            if (host().equals(where.getHost())) {
                if ("/".equals(where.getPath())) return false;
                where = Uri.parse(SITE + where.getPath().substring(1));
            }
            try { startActivity(new Intent(Intent.ACTION_VIEW, where)); } catch (RuntimeException nobody) { /* No browser here. */ }
            return true;
        }
    }

    private static String kind(String name) {
        if (name.endsWith(".html")) return "text/html";
        if (name.endsWith(".js")) return "text/javascript";
        if (name.endsWith(".png")) return "image/png";
        if (name.endsWith(".webmanifest")) return "application/manifest+json";
        return name.endsWith(".txt") ? "text/plain" : "application/octet-stream";
    }

    /** The page as if the text from the other app was what it had kept. */
    private InputStream begun(InputStream page) throws IOException {
        String all = new String(bytes(page), StandardCharsets.UTF_8);
        String text = JSONObject.quote(text().replace("\r\n", "\n")).replace("<", "\\u003c").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029");
        String first = "<head>\n<script>localStorage.clear();localStorage.setItem('write.text.1'," + text + ")</script>";
        return new ByteArrayInputStream(all.replace("<head>", first).getBytes(StandardCharsets.UTF_8));
    }

    private static byte[] bytes(InputStream from) throws IOException {
        ByteArrayOutputStream all = new ByteArrayOutputStream();
        byte[] some = new byte[65536];
        for (int many; (many = from.read(some)) > 0; ) all.write(some, 0, many);
        return all.toByteArray();
    }
}
