import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { BrowserRouter, Routes, Route } from 'react-router-dom'
import './index.css'
import App from './App.tsx'
import RepoList from './pages/RepoList.tsx' // Make sure this file exists!

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<RepoList />} />
        <Route path="/repo/:name" element={<App />} />
      </Routes>
    </BrowserRouter>
  </StrictMode>,
)