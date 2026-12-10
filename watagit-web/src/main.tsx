import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { BrowserRouter, Routes, Route } from 'react-router-dom' 
import './index.css'
import RepoList from './pages/RepoList'   
import RepoView from './pages/RepoView'
import BlobView from './pages/BlobView'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<RepoList />} />
        <Route path="/repo/:name" element={<RepoView />} />
        <Route path="/repo/:name/blob/*" element={<BlobView />} />
      </Routes>
    </BrowserRouter>
  </StrictMode>,
)