import s from "./cta.module.css";
import { Spotlight } from "./spotlight";

/**
 * Adapted from the "Spotlight CTA" block in copy-any-ui (MIT).
 * Layout and WebGL spotlight motion are kept; copy and palette are Keryx's.
 */
export default function CtaSection() {
  return (
    <section className={s.root} aria-labelledby="cta-title">
      <Spotlight>
        <span className={s.tag}>Free · MIT · Open source</span>
        <h2 id="cta-title" className={s.title} data-lit>
          Say it.
          <br />
          <em>It’s written.</em>
        </h2>
        <p className={s.sub}>
          Stop renting your keyboard from a cloud startup. Clone Keryx, hold one key and speak.
          Your words stay on your machine.
        </p>
        <div className={s.actions}>
          <a href="#install" className={s.button} data-lit>
            Install for free
          </a>
          <a
            href="https://github.com/subhwastaken/Keryx"
            target="_blank"
            rel="noreferrer"
            className={s.ghost}
          >
            View on GitHub
          </a>
        </div>
        <p className={s.note}>no subscription · no telemetry · no lock-in</p>
      </Spotlight>
    </section>
  );
}
