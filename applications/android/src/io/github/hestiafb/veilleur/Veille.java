package io.github.hestiafb.veilleur;

import android.service.dreams.DreamService;

/** The Android screen saver: the same island, without any button. It closes at the first touch. */
public final class Veille extends DreamService {
    private Page page;

    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        setInteractive(false);
        setFullscreen(true);
        page = new Page(this, true, this::finish);
        setContentView(page);
    }

    @Override
    public void onDreamingStarted() {
        super.onDreamingStarted();
        Ile.hideBars(getWindow());
    }

    @Override
    public void onDetachedFromWindow() {
        if (page != null) page.destroy();
        page = null;
        super.onDetachedFromWindow();
    }
}
