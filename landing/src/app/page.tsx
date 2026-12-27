import AnnouncementBar from "@/components/landing/AnnouncementBar";
import Nav from "@/components/landing/Nav";
import Hero from "@/components/landing/Hero";
import LogoStrip from "@/components/landing/LogoStrip";
import Marquee from "@/components/landing/Marquee";
import SpeedSection from "@/components/landing/SpeedSection";
import HowItWorks from "@/components/landing/HowItWorks";
import VoiceStage from "@/components/landing/VoiceStage";
import Personalize from "@/components/landing/Personalize";
import Features from "@/components/landing/Features";
import Pipeline from "@/components/landing/Pipeline";
import Comparison from "@/components/landing/Comparison";
import Faq from "@/components/landing/Faq";
import QuickStart from "@/components/landing/QuickStart";
import FinalCta from "@/components/landing/FinalCta";
import Footer from "@/components/landing/Footer";
import SmoothScroll from "@/components/landing/SmoothScroll";

export default function Home() {
  return (
    <>
      <AnnouncementBar />
      <SmoothScroll />
      <Nav />
      <main className="relative overflow-x-clip">
        <Hero />
        <LogoStrip />
        <SpeedSection />
        <HowItWorks />
        <VoiceStage />
        <Personalize />
        <Marquee />
        <Features />
        <Pipeline />
        <Comparison />
        <Faq />
        <QuickStart />
        <FinalCta />
      </main>
      <Footer />
    </>
  );
}
