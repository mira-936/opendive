import { notFound } from "next/navigation";
import { CompanyDetails, Mail, TextPage } from "@/components/text-page";
import { COMPANY } from "@/lib/company";
import { COMPANY_PAGES, companyPageMetadata } from "@/lib/company-pages";

export const metadata = companyPageMetadata(COMPANY_PAGES.privacy);

/** What this says must match what the app and the site do (src/instrumentation-client.ts, the chat in src/app/layout.tsx). */
export default function PrivacyPage() {
  if (!COMPANY) notFound();
  return (
    <TextPage title={COMPANY_PAGES.privacy.title} intro="The app sends us nothing about you. This website records visits." updated="December 18, 2026">
      <h2>The app</h2>
      <p>The app has no accounts and no server of its own. What you ask for, your screen and your voice never come to us.</p>
      <p>When you ask for something in plain words, each turn gives the model you chose:</p>
      <ul>
        <li>
          <strong>Your words.</strong> What you asked, what you said since, and what was done so far.
        </li>
        <li>
          <strong>Your screen.</strong> A picture of your main display. Anything visible on it is in the picture, so close what you do not want to send.
        </li>
        <li>
          <strong>On Windows, the controls of the window in front.</strong> What its buttons, fields, links, list items and the like are called, and where they are. A name can be telling, such as that of a file or a message in a list. What is written in a field is not read for this, but the picture shows it if you can see it. On macOS only the picture is used.
        </li>
      </ul>
      <p>Where that goes, and your voice with it, depends on the connection you chose:</p>
      <ul>
        <li>
          <strong>ChatGPT subscription.</strong> To OpenAI, through the Codex program you signed in to. Your own computer writes down what you say, so the sound is sent nowhere; the words are sent as what you asked. This needs one download, which the app asks about first. It comes from huggingface.co, which receives your IP address.
        </li>
        <li>
          <strong>OpenRouter or OpenAI key.</strong> To that provider, with your key. The sound of what you say goes there too, to be written down. OpenRouter passes what it gets on to the company that runs the model.
        </li>
        <li>
          <strong>Ollama.</strong> Nowhere: it stays on your computer. What you say is written down there too, after the same download.
        </li>
        <li>
          <strong>A server of your own.</strong> To the address you gave, with the key if you gave one. The sound of what you say goes there too, if the server takes speech. If not, your own computer writes it down, after the same download. If it runs on your computer, the app sends it nowhere else.
        </li>
      </ul>
      <p>While the microphone is on, the quiet between what you say is left out, but a loud noise may be taken for speech. The app keeps no sound.</p>
      <p>A command you write yourself, such as a click at a place, is carried out on your computer and sent nowhere. Only an &quot;open&quot; that finds nothing to open is then sent as something you asked for.</p>
      <p>Your settings, your key and the total you spent are kept in files on your computer. The key is sent only to the provider or server it is for. What each provider does with what it receives is in its own terms and privacy policy.</p>
      <p>Version 0.1.3 and older send no names of controls, and have no voice with a ChatGPT subscription. Version 0.1.4 and older have none with Ollama, or with a server that takes no speech.</p>
      <p>When the app starts, it asks this website which version is the newest, to tell you when one is out. Nothing is sent with the question: not who you are, and not which version you have. As with any request, the company that hosts this website receives your IP address. A copy from the Microsoft Store does not ask: the Store updates it.</p>
      <p>Once SignPath Foundation approves opendive, it signs the Windows installer for free, with SignPath.io. They receive the installer to sign it, and nothing about you.</p>

      <h2>This website</h2>
      <p>We may record visits with PostHog, a service that stores them for us, to see which pages are read and what is confusing:</p>
      <ul>
        <li>the pages you open, and the page you came from;</li>
        <li>a replay of the visit: what the page showed, and how you scrolled, moved and clicked;</li>
        <li>your browser, your device and your IP address.</li>
      </ul>
      <p>Anything typed into a field is masked, and we do not log clicks apart from the replay. Visits are never tied to a name, so they do not say who you are.</p>
      <p>PostHog sets no cookie. It keeps a random number in your browser&apos;s storage to tell one visitor from another, and the site keeps your choice of light or dark there. Clear the site&apos;s data in your browser to remove both.</p>
      <p>Turn on &quot;Do Not Track&quot; in your browser and PostHog records nothing.</p>
      <p>As with any website, the company that hosts this one also receives your IP address when you open a page.</p>

      <p>We count downloads: the system, the version and the time. Nothing about you is kept with them.</p>
      <p>Before a download, we may ask Google&apos;s reCAPTCHA whether you are a robot. Google then receives your IP address and details of your browser, may set a cookie, and its own privacy policy covers them.</p>

      <h2>The chat</h2>
      <p>Where the site shows a chat button, the chat loads with each page. It tells our chat service the address and title of the page and the page you came from, and the service receives your IP address. It keeps a random token in your browser&apos;s storage, so a conversation is still there when you come back.</p>
      <p>What you write or attach there is stored, and answered by an AI model or by a person. The model&apos;s provider receives what it answers. A replay of your visit can show the conversation.</p>

      <h2>If you made an account before</h2>
      <p>This website no longer has accounts or sells anything. If you made an account while it did, we still have your email address, when the account was made, what you bought, and the IP address of your last sign-in codes. Write to us and we delete it.</p>

      <h2>If you write to us</h2>
      <p>We keep your message and email address to answer you. We do not sell them, or anything else about you.</p>

      <h2>Your rights</h2>
      <p>
        You can ask to see, correct or delete what we have about you: <Mail to={COMPANY} />. Visits carry no name, so we may not be able to tell which were yours. You can also complain to the data protection authority where you live.
      </p>

      <h2>Changes</h2>
      <p>When something changes, we change this page and its date.</p>

      <h2>Who is responsible</h2>
      <CompanyDetails company={COMPANY} />
    </TextPage>
  );
}
