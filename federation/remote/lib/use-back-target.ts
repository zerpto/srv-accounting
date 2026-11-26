import { useHost } from "../host";

/**
 * Where an edit form goes back to (Cancel, and after saving). Edit links on a view add
 * `?from=detail`; then `go()` steps back in history, which restores exactly what the user had (the
 * list with its side panel open). Anywhere else it goes to the list.
 */
export function useBackTarget(listHref: string, detailHref: string | undefined) {
  const { search, navigate } = useHost();
  const fromDetail = Boolean(detailHref) && new URLSearchParams(search).get("from") === "detail";
  const href = fromDetail && detailHref ? detailHref : listHref;

  function go() {
    // Opened in a fresh tab there is nothing to step back to.
    if (fromDetail && window.history.length > 1) window.history.back();
    else navigate(href);
  }

  return { go };
}
