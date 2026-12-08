import { downloadUrl } from "../content/downloads";
import { formatBytes } from "../lib/format";
import { track } from "../lib/track";
import { UnsignedHelp } from "./UnsignedHelp";

/** A download link for a file named in downloads.ts, or a disabled "coming soon" state without a URL. */
/** An installer (.exe) also gets the "Windows says it's unsafe?" help, unless `help` is false. */
export function DownloadButton({
  file,
  sizeBytes,
  label = "Download",
  sha256,
  help = true,
  showMeta = true,
}: {
  file: string;
  sizeBytes?: number;
  label?: string;
  sha256?: string;
  help?: boolean;
  showMeta?: boolean;
}) {
  const url = downloadUrl(file);
  const size = sizeBytes ? formatBytes(sizeBytes) : "";
  const meta = showMeta ? (
    <span className="download-meta">
      <code>{file}</code>
      {size ? <span> · {size}</span> : null}
    </span>
  ) : null;
  if (!url) {
    return (
      <div className="download">
        <button type="button" className="btn" disabled>
          Link coming soon
        </button>
        {meta}
      </div>
    );
  }
  return (
    <>
      <div className="download">
        <a
          className="btn primary"
          href={url}
          download={file}
          rel="noopener"
          onClick={() => track({ type: "download", target: file })}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14" />
          </svg>
          {label}
        </a>
        {meta}
      </div>
      {help && file.endsWith(".exe") ? (
        <UnsignedHelp file={file} sha256={sha256} />
      ) : null}
    </>
  );
}
