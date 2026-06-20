import puppeteer from 'puppeteer';

(async () => {
  const browser = await puppeteer.launch({ headless: 'new' });
  const page = await browser.newPage();
  
  page.on('console', msg => console.log('PAGE LOG:', msg.text()));
  page.on('pageerror', err => console.log('PAGE ERROR:', err.message));
  
  console.log("Navigating to http://localhost:5173 ...");
  try {
    await page.goto('http://localhost:5173', { waitUntil: 'networkidle0', timeout: 10000 });
  } catch(e) {
    console.log("Navigation timeout, checking if page is loaded...");
  }
  
  console.log("Waiting for Simulation to initialize...");
  await page.waitForFunction(() => window.useSimStore && window.useSimStore.getState().initialized, { timeout: 15000 });
  
  console.log(`Sim initialized. Running at 10x speed for 5 seconds...`);
  
  await page.evaluate(() => {
    window.useSimStore.getState().setSpeed(10);
  });
  
  await new Promise(r => setTimeout(r, 5000));
  
  console.log("Pausing sim to fetch data...");
  await page.evaluate(() => {
    window.useSimStore.getState().setSpeed(0);
  });
  await new Promise(r => setTimeout(r, 1000));
  
  const stats = await page.evaluate(async () => {
    const state = window.useSimStore.getState();
    const ticks = state.tick;
    const settlements = state.settlements;
    return { ticks, settlements };
  });
  
  console.log(`[Results] Ticks: ${stats.ticks} | Settlements: ${stats.settlements.length}`);
  console.log("Settlement Politics & Influence:");
  for (const s of stats.settlements) {
    console.log(` - ${s.name} (${s.settlement_type}): Pop ${s.population} | Leader: ${s.leader_name || 'None'} | Influence: ${s.influence}`);
    console.log(`   RAW: ${JSON.stringify(s)}`);
  }
  
  await browser.close();
})();
