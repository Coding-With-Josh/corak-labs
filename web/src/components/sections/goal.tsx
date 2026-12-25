import Image from "next/image";

export const Goal = () => {
  return (
    <div className="relative isolate flex flex-col max-w-screen items-center justify-center bg-[#ff5900] text-black h-[80vh] overflow-hidden">
  {/* <Image
    src="/arm.svg"
    alt=""
    width={938}
    height={982}
    className="pointer-events-none absolute -z-10 -top-20 right-[-5rem] h-auto w-full opacity-25 md:-top-1 md:right-0 md:w-1/2"
  /> */}
      <h2
        // data-reveal-02="chars"
        // data-scroll="scrub"
        aria-label="Our goal is to create artificial intelligence that can observe, understand and remember the patterns in human behavior; that is AI that adapts to each person, instead of making people adapt to it, and gets more useful the longer it knows you."
        className="text-5xl max-w-7xl text-center font-headline font-medium tracking-tighter"
      >
        Our goal is to create Artificial Intelligence that can observe, understand and remember the patterns in human behavior; that is AI that adapts to each person, instead of making people adapt to it, and gets more useful the longer it knows you.
      </h2>
      <div className="w-[8rem] h-[1px] rounded-full bg-black mt-10" />
      <h2 className="text-lg text-center tracking-tight font-medium mt-3">Joshua Idele <br/> Founder, Corak Labs</h2>
    </div>
  );
};