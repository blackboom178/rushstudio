package com.rushverse.rushstudio;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.util.Log;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Calendar;

/**
 * "A new version is out", "a new video is out", "there is news": told by the
 * phone, for people who switched it on. There is no account and no push
 * service behind it: a few times a day Android lets this look at RushStudio's
 * own site. The question says nothing about the phone or the person.
 */
public class NewsJob extends JobService {
    private static final String TAG = "RushStudioNews";
    private static final int JOB = 41012;
    private static final int NOTIF_VERSION = 41013;
    private static final int NOTIF_NEWS = 41014;
    private static final int NOTIF_VIDEO = 41015;
    private static final String CH_VERSION = "rushstudio_new_version";
    private static final String CH_NEWS = "rushstudio_news";
    private static final long EVERY = 6 * 3600_000L;
    private static final int LONGEST = 16 * 1024;

    static SharedPreferences saved(Context c) {
        return c.getSharedPreferences("rush_news", Context.MODE_PRIVATE);
    }

    /** Switches it on for a site ("https://…/ping"), or off with "". */
    static void set(Context c, String url) {
        JobScheduler jobs = (JobScheduler) c.getSystemService(Context.JOB_SCHEDULER_SERVICE);
        if (jobs == null) {
            return;
        }
        if (url.isEmpty()) {
            jobs.cancel(JOB);
            saved(c).edit().clear().apply();
            return;
        }
        SharedPreferences s = saved(c);
        boolean same = url.equals(s.getString("url", ""));
        s.edit().putString("url", url).apply();
        if (same && jobs.getPendingJob(JOB) != null) {
            return;
        }
        jobs.schedule(new JobInfo.Builder(JOB, new ComponentName(c, NewsJob.class))
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setPeriodic(EVERY)
            .setPersisted(true)
            .build());
    }

    private volatile Thread work;

    @Override
    public boolean onStartJob(JobParameters params) {
        work = new Thread(() -> {
            boolean again = false;
            try {
                look();
            } catch (Exception e) {
                // No internet after all: the next turn will do.
                Log.i(TAG, "no answer: " + e.getClass().getSimpleName());
            }
            jobFinished(params, again);
        }, "rush-news");
        work.start();
        return true;
    }

    @Override
    public boolean onStopJob(JobParameters params) {
        Thread t = work;
        if (t != null) {
            t.interrupt();
        }
        return false;
    }

    private static boolean night() {
        int hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY);
        return hour >= 22 || hour < 8;
    }

    private void look() throws Exception {
        SharedPreferences s = saved(this);
        String url = s.getString("url", "");
        if (url.isEmpty()) {
            return;
        }
        boolean first = !s.contains("build");
        // What came at night waits for the morning.
        if (night() && !first) {
            return;
        }
        JSONObject a = new JSONObject(ask(url));
        JSONObject news = a.optJSONObject("news");
        JSONObject video = a.optJSONObject("video");
        int build = a.optInt("build", 0);
        long newsId = news == null ? 0 : news.optLong("id", 0);
        String videoId = video == null ? "" : video.optString("id", "");
        // (By its date: when the newest one is taken down, an old one comes first again.)
        long videoAt = video == null ? 0 : video.optLong("at", 0);

        // Switched on just now, or the app is open and shows it itself: what is
        // there already is not news.
        boolean quiet = first || RushStudioActivity.onScreen;
        int lastBuild = Math.max(s.getInt("build", 0), appBuild());
        if (!quiet) {
            if (build > lastBuild) {
                say(NOTIF_VERSION, CH_VERSION, "A new RushStudio is out",
                    or(words(a.optString("notes", ""), 160), "Tap to get it. Your games stay where they are."), openApp());
            }
            if (newsId > s.getLong("news", 0)) {
                String title = words(news.optString("title", ""), 90);
                if (!title.isEmpty()) {
                    say(NOTIF_NEWS, CH_NEWS, title, or(words(news.optString("text", ""), 200), "Tap to read it in RushStudio."), openApp());
                }
            }
            if (videoAt > s.getLong("video", 0) && videoId.matches("[\\w-]{11}")) {
                Intent watch = new Intent(Intent.ACTION_VIEW, Uri.parse("https://www.youtube.com/watch?v=" + videoId));
                watch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                say(NOTIF_VIDEO, CH_NEWS, "New Rushverse video", or(words(video.optString("title", ""), 120), "Tap to watch it."), watch);
            }
        }
        s.edit()
            .putInt("build", Math.max(build, lastBuild))
            .putLong("news", Math.max(newsId, s.getLong("news", 0)))
            .putLong("video", Math.max(videoAt, s.getLong("video", 0)))
            .apply();
    }

    /** Only one line of text, without anything that isn't text. */
    private static String words(String t, int most) {
        String clean = t.replaceAll("\\p{Cntrl}+", " ").trim();
        return clean.length() > most ? clean.substring(0, most).trim() + "\u2026" : clean;
    }

    private static String or(String a, String b) {
        return a.isEmpty() ? b : a;
    }

    /** The build number inside Android's version code (its last three digits). */
    private int appBuild() {
        try {
            return (int) (getPackageManager().getPackageInfo(getPackageName(), 0).getLongVersionCode() % 1000);
        } catch (Exception e) {
            return 0;
        }
    }

    private static String ask(String address) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(address).openConnection();
        try {
            c.setConnectTimeout(15_000);
            c.setReadTimeout(15_000);
            c.setInstanceFollowRedirects(false);
            c.setUseCaches(false);
            c.setRequestProperty("User-Agent", "RushStudio");
            if (c.getResponseCode() != 200) {
                throw new java.io.IOException("status " + c.getResponseCode());
            }
            try (InputStream in = c.getInputStream()) {
                ByteArrayOutputStream all = new ByteArrayOutputStream();
                byte[] buf = new byte[4096];
                int n;
                while ((n = in.read(buf)) > 0) {
                    all.write(buf, 0, n);
                    if (all.size() > LONGEST) {
                        throw new java.io.IOException("too long");
                    }
                }
                return new String(all.toByteArray(), StandardCharsets.UTF_8);
            }
        } finally {
            c.disconnect();
        }
    }

    private Intent openApp() {
        Intent open = new Intent(this, RushStudioActivity.class);
        open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        return open;
    }

    private void say(int id, String channel, String title, String text, Intent tap) {
        NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        nm.createNotificationChannel(new NotificationChannel(CH_VERSION, "New versions", NotificationManager.IMPORTANCE_DEFAULT));
        nm.createNotificationChannel(new NotificationChannel(CH_NEWS, "Videos and news", NotificationManager.IMPORTANCE_DEFAULT));
        PendingIntent open = PendingIntent.getActivity(this, id, tap, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        nm.notify(id, new Notification.Builder(this, channel)
            .setSmallIcon(getResources().getIdentifier("ic_notice", "drawable", getPackageName()))
            .setColor(0xFF2A6BFF)
            .setContentTitle(title)
            .setContentText(text)
            .setStyle(new Notification.BigTextStyle().bigText(text))
            .setContentIntent(open)
            .setAutoCancel(true)
            .build());
    }
}
