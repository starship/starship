import { useRoute, useRouter } from "vitepress";
import DefaultTheme from "vitepress/theme";
import { defineComponent, h, nextTick, onBeforeUnmount, onMounted, watch } from "vue";
import { data as moduleAnchors } from "./moduleAnchors.data";
import "./index.css";

const Layout = defineComponent({
    setup() {
        const route = useRoute();
        const router = useRouter();

        const redirectLegacyConfigAnchor = () => {
            const pathname = window.location.pathname;
            if (!/^(\/[a-z]{2,3}-[A-Z]{2})?\/config\/?$/.test(pathname)) {
                return;
            }

            const hash = window.location.hash.slice(1);
            if (!hash) {
                return;
            }

            const anchor = decodeURIComponent(hash).toLowerCase();
            const target = moduleAnchors[anchor];
            if (!target || document.getElementById(anchor)) {
                return;
            }

            const base = pathname.endsWith("/") ? pathname : `${pathname}/`;
            window.history.replaceState(null, "", pathname);
            router.go(`${base}modules/${target}`);
        };

        onMounted(() => {
            redirectLegacyConfigAnchor();
            window.addEventListener("hashchange", redirectLegacyConfigAnchor);
        });

        onBeforeUnmount(() => {
            window.removeEventListener("hashchange", redirectLegacyConfigAnchor);
        });

        watch(
            () => route.path,
            () => {
                nextTick(redirectLegacyConfigAnchor);
            },
        );

        return () => h(DefaultTheme.Layout);
    },
});

export default {
    extends: DefaultTheme,
    Layout,
};
