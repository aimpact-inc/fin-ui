import { host, mount, Scroll, Text, View } from "nsh";
import { WebSourced, type Locale } from "fin-ui";
import "./palette";
import { WEB_FIXTURES } from "./web-fixtures";

const { locale = "zh-Hant" } = (host.params ?? {}) as { locale?: Locale };

/** Figures read on web pages, in each view they can take. Every address opens here, as in an app with a page panel. */
function Web() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Each of={Object.keys(WEB_FIXTURES)} key={(name) => name}>
          {(name) => (
            <View testID={`web-${name()}`} class="gap-2 rounded-xl border border-border bg-card p-4">
              <Text class="text-sm font-semibold text-card-foreground">{name()}</Text>
              <WebSourced snapshot={WEB_FIXTURES[name()]} locale={locale} allowedOrigins={["*"]} onOpenLink={(event) => console.log(event.url)} />
            </View>
          )}
        </Each>
      </View>
    </Scroll>
  );
}

mount(Web);
