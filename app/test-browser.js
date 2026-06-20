import puppeteer from 'puppeteer';
import path from 'path';
import fs from 'fs';

function getBrowserPath() {
  const paths = [
    'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
    'C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe',
    'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
    `${process.env.LOCALAPPDATA}\\Google\\Chrome\\Application\\chrome.exe`
  ];
  for (const p of paths) {
    if (fs.existsSync(p)) {
      console.log(`Found browser at: ${p}`);
      return p;
    }
  }
  return null;
}

async function run() {
  const browserPath = getBrowserPath();
  if (!browserPath) {
    throw new Error('Could not find Google Chrome or Microsoft Edge installed on this Windows system.');
  }

  const browser = await puppeteer.launch({
    headless: true,
    executablePath: browserPath,
    args: ['--no-sandbox', '--disable-setuid-sandbox']
  });

  const page = await browser.newPage();
  
  // Set viewport to a standard resolution
  await page.setViewport({ width: 1280, height: 720 });

  const consoleLogs = [];
  const pageErrors = [];

  page.on('console', msg => {
    const text = msg.text();
    const type = msg.type();
    consoleLogs.push(`[CONSOLE][${type.toUpperCase()}] ${text}`);
    console.log(`[Browser Console] ${type.toUpperCase()}: ${text}`);
  });

  page.on('pageerror', err => {
    pageErrors.push(err.toString());
    console.error(`[Browser PageError] ${err.toString()}`);
  });

  page.on('requestfailed', request => {
    const url = request.url();
    const failure = request.failure();
    console.warn(`[Browser Request Failed] ${url}: ${failure ? failure.errorText : 'unknown error'}`);
  });

  console.log('Navigating to http://localhost:5173/...');
  try {
    await page.goto('http://localhost:5173/', { waitUntil: 'networkidle0', timeout: 15000 });
  } catch (e) {
    console.warn('Navigation timeout or networkidle0 not reached. Continuing...');
  }

  // Wait an extra 3 seconds for rendering/WASM execution
  await new Promise(resolve => setTimeout(resolve, 3000));

  // Extract settlements data from Zustand store
  const storeData = await page.evaluate(() => {
    // @ts-ignore
    const simState = window.useSimStore ? window.useSimStore.getState() : null;
    // @ts-ignore
    const camState = window.useCameraStore ? window.useCameraStore.getState() : null;
    return {
      tick: simState?.tick,
      initialized: simState?.initialized,
      agentCount: simState?.agentCount,
      settlementsCount: simState?.settlements?.length,
      settlements: simState?.settlements,
      tileDataLength: simState?.tileData?.length,
      agentPositionsLength: simState?.agentPositions?.length,
      camX: camState?.x,
      camY: camState?.y,
      camZoom: camState?.zoom,
    };
  });
  console.log('Zustand Store States:', JSON.stringify(storeData, null, 2));

  // Take a screenshot
  const screenshotPath = 'C:\\Users\\arjun\\.gemini\\antigravity\\brain\\158f8085-90ca-4dd3-9a75-a120490f1883\\screenshot.png';
  console.log(`Saving screenshot to ${screenshotPath}...`);
  await page.screenshot({ path: screenshotPath });

  console.log('--- Summary of Page Errors ---');
  if (pageErrors.length === 0) {
    console.log('No page errors detected.');
  } else {
    pageErrors.forEach(err => console.log(`- ${err}`));
  }

  await browser.close();
  console.log('Browser test finished.');
}

run().catch(err => {
  console.error('Fatal error running browser test:', err);
  process.exit(1);
});
