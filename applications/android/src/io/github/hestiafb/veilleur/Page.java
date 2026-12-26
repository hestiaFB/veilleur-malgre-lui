package io.github.hestiafb.veilleur;

import android.annotation.SuppressLint;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Color;
import android.net.Uri;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.ByteArrayInputStream;
import java.io.IOException;

/** The web page of the Veilleur, read from the application itself: only the weather goes through the network. */
@SuppressLint("ViewConstructor")
final class Page extends WebView {
    // The name Android keeps for pages shipped inside an application: it never leaves the device.
    private static final String HOST = "appassets.androidplatform.net";

    /** @param ended called when Android has closed the page, for want of memory for instance. */
    @SuppressLint("SetJavaScriptEnabled")
    Page(Context context, boolean dream, Runnable ended) {
        super(context);
        setBackgroundColor(Color.rgb(0x38, 0x3b, 0x62));
        setVerticalScrollBarEnabled(false);
        setHorizontalScrollBarEnabled(false);
        setOverScrollMode(OVER_SCROLL_NEVER);
        WebSettings s = getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        // The size of the letters chosen in Android would push the buttons off the screen.
        s.setTextZoom(100);
        setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                Uri uri = request.getUrl();
                if (!HOST.equals(uri.getHost())) return null;
                String name = uri.getPath() == null || uri.getPath().length() < 2 ? "index.html" : uri.getPath().substring(1);
                String type = name.endsWith(".html") ? "text/html" : name.endsWith(".wasm") ? "application/wasm" : name.endsWith(".png") ? "image/png" : "application/octet-stream";
                try {
                    return new WebResourceResponse(type, name.endsWith(".html") ? "utf-8" : null, view.getContext().getAssets().open(name));
                } catch (IOException e) {
                    return new WebResourceResponse("text/plain", "utf-8", 404, "Not Found", null, new ByteArrayInputStream(new byte[0]));
                }
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                if (HOST.equals(request.getUrl().getHost())) return false;
                // The credits open in the browser.
                try {
                    if (!dream) view.getContext().startActivity(new Intent(Intent.ACTION_VIEW, request.getUrl()));
                } catch (ActivityNotFoundException e) {
                    // No browser, on a television for instance: the link does nothing.
                }
                return true;
            }

            @Override
            public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
                ended.run();
                return true;
            }
        });
        loadUrl("https://" + HOST + "/?" + (dream ? "veille" : "app"));
    }
}
