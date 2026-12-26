import { hasNews, percent, type UpdateState } from "updates/api";
import { isNewer, whatsNew } from "updates/whatsNew";
import { en } from "i18n/translations/en";
import { es } from "i18n/translations/es";
import { ja } from "i18n/translations/ja";
import { zh } from "i18n/translations/zh";

const update = (over: Partial<UpdateState>): UpdateState => ({
  status: "available",
  version: "1.14.0",
  size: 1000,
  received: 0,
  ...over,
});

describe("what's new", () => {
  it("compares versions as numbers", () => {
    expect(isNewer("1.10.0", "1.9.9")).toBe(true);
    expect(isNewer("1.13", "1.13.0")).toBe(false);
    expect(isNewer("1.12.0", "1.13.0")).toBe(false);
  });

  it("shows after an update, not on a first install", () => {
    expect(whatsNew("1.14.0", "1.13.0", false)).toEqual({
      from: "1.13.0",
      to: "1.14.0",
    });
    expect(whatsNew("1.13.0", undefined, true)).toBeNull();
  });

  it("shows without the old version when that was never recorded", () => {
    expect(whatsNew("1.13.0", undefined, false)).toEqual({
      from: null,
      to: "1.13.0",
    });
  });

  it("stays away for the same or an older version", () => {
    expect(whatsNew("1.13.0", "1.13.0", false)).toBeNull();
    expect(whatsNew("1.12.0", "1.13.0", false)).toBeNull();
  });
});

describe("update news", () => {
  it("hides a skipped version but not a newer one", () => {
    expect(hasNews(update({}), "1.14.0")).toBe(false);
    expect(hasNews(update({ version: "1.15.0" }), "1.14.0")).toBe(true);
  });

  it("still shows a skipped version once it is downloading", () => {
    expect(hasNews(update({ status: "downloading" }), "1.14.0")).toBe(
      true
    );
  });

  it("has nothing to say without a version", () => {
    expect(
      hasNews(update({ status: "upToDate", version: null }), "")
    ).toBe(false);
  });

  it("knows the percentage only with a size", () => {
    expect(percent(update({ received: 455 }))).toBe(46);
    expect(percent(update({ size: null, received: 455 }))).toBeNull();
  });

  it("is translated into every language", () => {
    const keys = Object.keys(en.updates).sort();
    for (const language of [es, ja, zh]) {
      expect(Object.keys(language.updates).sort()).toEqual(keys);
    }
  });
});
